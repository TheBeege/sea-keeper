use sim::*;

/// Game data on the classic 24 x 24 map, which the tests' coordinates and numbers assume.
fn data() -> GameData {
    let mut d = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data"))
        .expect("data loads");
    d.world.width = 24;
    d.world.height = 24;
    d
}

#[test]
fn data_loads_and_validates() {
    let d = data();
    assert!(d.species.len() >= 65);
    for t in 1..=6 {
        assert!(d.species.iter().any(|s| s.tier == t), "no tier {t} species");
    }
    // Ids other threads (endgames, whale fall) depend on.
    for id in [
        "giant_squid",
        "elephant_seal",
        "swordfish",
        "mahi_mahi",
        "sea_lion",
        "sperm_whale",
        "cuvier_beaked_whale",
        "blue_whale",
        "humpback_whale",
        "common_dolphin",
        "mako_shark",
        "blue_shark",
        "great_white",
        "tiger_shark",
        "bottlenose_dolphin",
        "orca",
    ] {
        assert!(d.species.iter().any(|s| s.id == id), "missing {id}");
    }
    assert!(!d.goals.is_empty());
}

#[test]
fn unknown_food_is_rejected() {
    let mut d = data();
    d.species[4].diet[0].food = "unicorn".into();
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::UnknownFood { .. })
    ));
}

#[test]
fn empty_diet_is_rejected() {
    let mut d = data();
    let i = d
        .species
        .iter()
        .position(|s| s.role == Role::Consumer)
        .unwrap();
    d.species[i].diet.clear();
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::EmptyDiet(_))
    ));
}

#[test]
fn producer_without_energy_is_rejected() {
    let mut d = data();
    d.species[0].energy = None;
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::NoEnergy(_))
    ));
}

#[test]
fn duplicate_species_is_rejected() {
    let mut d = data();
    let copy = d.species[0].clone();
    d.species.push(copy);
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::DuplicateSpecies(_))
    ));
}

#[test]
fn tier_gap_is_rejected() {
    let mut d = data();
    let i = d.species.iter().position(|s| s.id == "anchovy").unwrap();
    d.species[i].diet = vec![DietItem {
        food: "sardine".into(),
        preference: 1.0,
    }];
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::TierGap { .. })
    ));
}

#[test]
fn same_seed_same_world() {
    let mut a = Sim::new(data(), 42, Start::Vents);
    let mut b = Sim::new(data(), 42, Start::Vents);
    a.run(300);
    b.run(300);
    assert_eq!(a.world, b.world);
    assert_eq!(a.glory, b.glory);
}

#[test]
fn different_seeds_differ() {
    let a = Sim::new(data(), 1, Start::Vents);
    let b = Sim::new(data(), 2, Start::Vents);
    assert_ne!(a.world.columns[0].depth, b.world.columns[0].depth);
}

#[test]
fn state_stays_finite_and_non_negative() {
    for seed in 0..4 {
        for start in [Start::Vents, Start::OpenOcean] {
            let mut s = Sim::new(data(), seed, start);
            for _ in 0..520 {
                s.step();
                assert!(s.world.pop.iter().all(|v| v.is_finite() && *v >= 0.0));
                assert!(s.world.cells.iter().all(|c| {
                    [c.nitrate, c.iron, c.silica, c.sulfide, c.detritus]
                        .iter()
                        .all(|v| v.is_finite() && *v >= 0.0)
                }));
                assert!(s.glory >= 0.0);
            }
        }
    }
}

#[test]
fn vents_start_has_bacteria_and_a_vent() {
    let s = Sim::new(data(), 7, Start::Vents);
    let b = s.species_index("sulfur_bacteria").unwrap();
    assert!(s.world.total(b) > 0.0);
    assert_eq!(s.rules[b].state, SpeciesState::Established);
    assert_eq!(s.world.vents.iter().filter(|v| v.active).count(), 1);
}

#[test]
fn open_start_has_no_vent() {
    let s = Sim::new(data(), 7, Start::OpenOcean);
    assert!(s.world.vents.is_empty());
    let d = s.species_index("diatoms").unwrap();
    assert!(s.world.total(d) > 0.0);
}

#[test]
fn earth_shake_opens_and_seals_a_vent() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    s.glory = 1000.0;
    let col = s.world.ridge_column();
    s.queue(Command {
        power: Power::EarthShake,
        col,
    })
    .unwrap();
    s.step();
    assert!(s.world.vents.iter().any(|v| v.col == col && v.active));
    // Cooldown blocks an immediate second use.
    assert!(matches!(
        s.queue(Command {
            power: Power::EarthShake,
            col
        }),
        Err(CommandError::OnCooldown { .. })
    ));
    s.cooldowns = [0; 4];
    s.queue(Command {
        power: Power::EarthShake,
        col,
    })
    .unwrap();
    s.step();
    assert!(!s.world.vents.iter().any(|v| v.col == col && v.active));
}

#[test]
fn powers_cost_glory_and_check_balance() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    s.glory = 5.0;
    let err = s.queue(Command {
        power: Power::SeedWaters,
        col: 100,
    });
    assert!(matches!(err, Err(CommandError::NotEnoughGlory { .. })));
    s.glory = 100.0;
    s.goals_done = vec![true; s.data.goals.len()]; // no goal rewards in this test
    s.queue(Command {
        power: Power::SeedWaters,
        col: 100,
    })
    .unwrap();
    s.step();
    assert!(s.glory < 100.0);
}

#[test]
fn seeding_adds_nutrients() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    s.glory = 100.0;
    let col = 100;
    let before = s.world.cells[World::cell_index(col, 0)].silica;
    s.queue(Command {
        power: Power::SeedWaters,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    let after = s.world.cells[World::cell_index(col, 0)].silica;
    assert!(after > before + 4.0);
}

#[test]
fn save_round_trip() {
    let mut s = Sim::new(data(), 9, Start::Vents);
    s.run(200);
    let bytes = s.save();
    let mut loaded = Sim::load(&bytes, data()).unwrap();
    assert_eq!(loaded.world, s.world);
    assert_eq!(loaded.tick, s.tick);
    // Continuing both gives the same result (RNG state was saved too).
    s.run(100);
    loaded.run(100);
    assert_eq!(loaded.world, s.world);
}

#[test]
fn corrupted_save_gives_error() {
    let s = Sim::new(data(), 9, Start::Vents);
    let mut bytes = s.save();
    bytes.truncate(bytes.len() / 2);
    assert!(Sim::load(&bytes, data()).is_err());
}

#[test]
fn species_arrive_and_establish() {
    let mut s = Sim::new(data(), 5, Start::Vents);
    s.run(13 * 4 * 5);
    assert!(
        s.established_count() >= 4,
        "only {} established",
        s.established_count()
    );
}

#[test]
fn vents_eventually_die() {
    let mut d = data();
    d.world.starting_vent_lifespan_seasons = 6;
    let mut s = Sim::new(d, 5, Start::Vents);
    s.run(13 * 7);
    assert!(s.world.vents.iter().all(|v| !v.active));
    let events: Vec<_> = s.drain_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::VentDied { .. }))
    );
}

#[test]
fn higher_tiers_need_longer_attraction() {
    let sim = Sim::new(data(), 1, Start::Vents);
    let by_tier = |t: u8| {
        let s = sim.data.species.iter().position(|d| d.tier == t).unwrap();
        sim.attraction_needed(s)
    };
    assert!(by_tier(3) > by_tier(2));
    assert!(by_tier(2) >= by_tier(1));
}

#[test]
fn founders_judge_a_local_patch_near_the_vent() {
    let mut sim = Sim::new(data(), 1, Start::Vents);
    sim.run(13 * 4);
    let worm = sim.species_index("giant_tubeworm").unwrap();
    let (supply, center) = sim.food_supply_at(worm);
    assert!(supply > 0.0, "a vent patch should feed tubeworms");
    let vent = sim.world.vents.iter().find(|v| v.active).unwrap().col;
    let (vx, vy) = sim.world.col_xy(vent);
    let (cx, cy) = sim.world.col_xy(center);
    assert!(
        vx.abs_diff(cx) <= 2 && vy.abs_diff(cy) <= 2,
        "patch should be at the vent"
    );
}

#[test]
fn goals_complete_in_order_and_pay_glory() {
    let mut s = Sim::new(data(), 1, Start::Vents);
    assert_eq!(s.active_goals(), vec![0, 1, 2]);
    s.run(13 * 8);
    let events: Vec<SimEvent> = s.drain_events();
    let first = events
        .iter()
        .any(|e| matches!(e, SimEvent::GoalCompleted { goal: 0 }));
    assert!(
        first,
        "first goal (any species settled) should be done within two years"
    );
    assert!(!s.active_goals().contains(&0));
}

#[test]
fn goal_with_unknown_species_is_rejected() {
    let mut d = data();
    d.goals[0].kind = sim::goals::GoalKind::Species("unicorn".into());
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::UnknownGoalSpecies(..))
    ));
}

#[test]
fn kelp_only_grows_in_shallow_water() {
    let sim = Sim::new(data(), 1, Start::Kelp);
    let kelp = sim.species_index("giant_kelp").unwrap();
    let max = sim.data.species[kelp].max_depth.unwrap();
    for col in 0..sim.world.columns.len() {
        let cell = World::cell_index(col, 0);
        if sim.world.columns[col].depth > max {
            assert_eq!(sim.world.pop(cell, kelp), 0.0, "kelp in deep column {col}");
        }
    }
    assert!(sim.world.total(kelp) > 0.0, "kelp start seeds kelp");
}

#[test]
fn coastal_upwelling_feeds_the_shelf() {
    let mut sim = Sim::new(data(), 1, Start::Kelp);
    let coast = sim.world.col_index(0, 12);
    let cell = World::cell_index(coast, 0);
    sim.world.cells[cell].nitrate = 0.0;
    sim.run(4);
    assert!(sim.world.cells[cell].nitrate > 0.0);
}

#[test]
fn south_is_warmer_than_north() {
    let sim = Sim::new(data(), 1, Start::Reef);
    let t = |y: usize| {
        let col = sim.world.col_index(10, y);
        sim.world.cells[World::cell_index(col, 0)].temperature
    };
    assert!(t(sim.world.height - 1) > t(0) + 5.0);
}

#[test]
fn reef_start_seeds_coral_in_warm_shallows() {
    let sim = Sim::new(data(), 1, Start::Reef);
    let coral = sim.species_index("reef_coral").unwrap();
    assert!(sim.world.total(coral) > 0.0);
    for col in 0..sim.world.columns.len() {
        let cell = World::cell_index(col, 0);
        if sim.world.pop(cell, coral) > 0.0 {
            assert!(sim.world.columns[col].depth <= 40.0);
            assert!(sim.world.cells[cell].temperature >= 18.0);
        }
    }
}

#[test]
fn raise_seabed_makes_shallows_until_the_floor() {
    let mut s = Sim::new(data(), 3, Start::Kelp);
    s.goals_done = vec![true; s.data.goals.len()];
    let col = (0..s.world.columns.len())
        .find(|&c| s.world.columns[c].depth > 1000.0)
        .unwrap();
    let before = s.world.columns[col].depth;
    s.glory = 1000.0;
    s.queue(Command {
        power: Power::RaiseSeabed,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    let after = s.world.columns[col].depth;
    assert!((after - before * 0.5).abs() < 1e-6, "{before} -> {after}");
    assert!((s.glory - (1000.0 - s.power_cost(Power::RaiseSeabed))).abs() < 1e-9);
    assert!(matches!(
        s.check_command(&Command {
            power: Power::RaiseSeabed,
            col
        }),
        Err(CommandError::OnCooldown { .. })
    ));
    // Keep raising: it stops at the floor and then refuses.
    let floor = s.data.powers.raise_seabed_min_depth;
    for _ in 0..20 {
        s.cooldowns = [0; 4];
        s.glory = 1000.0;
        if s.queue(Command {
            power: Power::RaiseSeabed,
            col,
        })
        .is_err()
        {
            break;
        }
        s.apply_pending_for_test();
    }
    assert!(s.world.columns[col].depth <= floor + 1.0);
    assert!(s.world.cells[World::cell_index(col, 0)].exists);
    assert!(
        !s.world.cells[World::cell_index(col, 2)].exists,
        "midnight band is gone"
    );
    s.cooldowns = [0; 4];
    assert!(matches!(
        s.check_command(&Command {
            power: Power::RaiseSeabed,
            col
        }),
        Err(CommandError::AlreadyShallow)
    ));
}

#[test]
fn seeps_leak_methane_on_the_slope_and_feed_a_food_web() {
    let mut s = Sim::new(data(), 5, Start::Seeps);
    assert_eq!(s.world.seeps.len(), 3);
    for &c in &s.world.seeps {
        let d = s.world.columns[c].depth;
        assert!((500.0..=2500.0).contains(&d), "seep at {d} m");
        assert!(s.world.cells[World::cell_index(c, SEAFLOOR)].methane > 0.0);
    }
    let archaea = s.species_index("methane_archaea").unwrap();
    assert!(s.world.total(archaea) > 0.0, "seeps start seeds archaea");
    // Archaea turn methane into sulfide, which feeds the tubeworms and clams.
    s.run(s.ticks_per_season() * 4 * 8);
    let est = |s: &Sim, id: &str| {
        s.rules[s.species_index(id).unwrap()].state == SpeciesState::Established
    };
    assert!(est(&s, "methane_archaea"));
    assert!(
        est(&s, "seep_mussel") || est(&s, "seep_tubeworm") || est(&s, "seep_clam"),
        "a seep host settles within 8 years"
    );
}

#[test]
fn seeps_do_not_shift_the_rest_of_the_map() {
    // Seeps are placed without the RNG, so the same seed gives the same ridge as before.
    let a = Sim::new(data(), 9, Start::Vents);
    let b = Sim::new(data(), 9, Start::Seeps);
    assert_eq!(a.world.columns.len(), b.world.columns.len());
    for c in 0..a.world.columns.len() {
        assert_eq!(a.world.columns[c].depth, b.world.columns[c].depth);
    }
}

#[test]
fn earth_shake_wakes_a_dormant_seep() {
    let mut s = Sim::new(data(), 4, Start::OpenOcean);
    assert!(
        !s.world.any_seep_active(),
        "seeps sleep unless you start there"
    );
    s.glory = 100.0;
    let col = s.world.seeps[0];
    let vents_before = s.world.vents.len();
    s.queue(Command {
        power: Power::EarthShake,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    assert!(s.world.seep_active[0]);
    assert_eq!(s.world.vents.len(), vents_before, "no vent opened");
    assert!(s.drain_events().contains(&SimEvent::SeepWoken { col }));
    s.run(2);
    assert!(s.world.cells[World::cell_index(col, SEAFLOOR)].methane > 0.0);
}

#[test]
fn big_animals_wait_for_the_tier_below() {
    let mut s = Sim::new(data(), 1, Start::OpenOcean);
    let whale = s.species_index("blue_whale").unwrap();
    let krill = s.species_index("krill").unwrap();
    let seal = s.species_index("sea_lion").unwrap();
    // Plenty of krill is not enough on its own.
    s.rules[krill].state = SpeciesState::Established;
    assert!(!s.tier_gate_open(whale));
    s.rules[seal].state = SpeciesState::Established;
    assert!(s.tier_gate_open(whale));
    // Tier 4 and below are never gated.
    let tuna = s.species_index("bluefin_tuna").unwrap();
    let fresh = Sim::new(data(), 1, Start::OpenOcean);
    assert!(fresh.tier_gate_open(tuna));
}

#[test]
fn divers_feed_in_the_bands_below() {
    // A sperm whale at the surface of a deep zone eats grenadiers on the seafloor
    // far below it; without the whale they are left alone.
    let run = |with_whale: bool| {
        let mut s = Sim::new(data(), 3, Start::Vents);
        let col = (0..s.world.columns.len())
            .find(|&c| (0..SLOTS).all(|k| s.world.cells[World::cell_index(c, k)].exists))
            .expect("a deep zone");
        let gren = s.species_index("grenadier").unwrap();
        let whale = s.species_index("sperm_whale").unwrap();
        let floor = World::cell_index(col, SEAFLOOR);
        *s.world.pop_mut(floor, gren) = 5.0;
        if with_whale {
            *s.world.pop_mut(World::cell_index(col, 0), whale) = 5.0;
        }
        s.step();
        s.world.pop(floor, gren)
    };
    let alone = run(false);
    let hunted = run(true);
    assert!(hunted < alone - 0.01, "grenadiers {hunted} vs {alone}");
}
