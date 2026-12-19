use sim::*;

/// Game data on the classic 24 x 24 map, which the tests' coordinates and numbers assume.
fn data() -> GameData {
    let mut d = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data"))
        .expect("data loads");
    d.world.width = 24;
    d.world.height = 24;
    // Most tests check how the sea itself behaves; tending has its own tests below.
    d.world.tend_seasons = 0;
    d
}

/// Game data as shipped: founders only settle where Poseidon has tended the sea.
fn tended_data() -> GameData {
    let mut d = data();
    d.world.tend_seasons =
        data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data"))
            .expect("data loads")
            .world
            .tend_seasons;
    assert!(
        d.world.tend_seasons > 0,
        "tending is on in the shipped data"
    );
    d
}

fn settled(s: &Sim) -> usize {
    s.rules
        .iter()
        .filter(|r| r.state == SpeciesState::Established)
        .count()
}

#[test]
fn an_untended_sea_never_gains_a_species() {
    for start in [
        Start::Vents,
        Start::Seeps,
        Start::OpenOcean,
        Start::Kelp,
        Start::Reef,
        Start::Polar,
    ] {
        let mut s = Sim::new(tended_data(), 3, start);
        let at_start = settled(&s);
        let mut arrived = 0;
        for _ in 0..6 * 4 * s.ticks_per_season() {
            s.step();
            arrived += s
                .drain_events()
                .iter()
                .filter(|e| matches!(e, SimEvent::Arrived { .. }))
                .count();
        }
        assert_eq!(arrived, 0, "{start:?}: founders came to an untended sea");
        assert!(
            settled(&s) <= at_start,
            "{start:?}: gained species untended"
        );
    }
}

#[test]
fn founders_settle_where_poseidon_tends() {
    let mut s = Sim::new(tended_data(), 3, Start::OpenOcean);
    let home = s.home_col();
    let at_start = settled(&s);
    let mut cols = Vec::new();
    for _ in 0..4 * 4 * s.ticks_per_season() {
        s.glory = s.glory.max(100.0);
        let _ = s.queue(Command {
            power: Power::StirCurrents,
            col: home,
        });
        s.step();
        for e in s.drain_events() {
            if let SimEvent::Arrived { col, .. } = e {
                cols.push(col);
            }
        }
    }
    assert!(!cols.is_empty(), "nobody came to a tended patch");
    let r = s.data.world.attraction_radius as i64 + 2;
    let (hx, hy) = s.world.col_xy(home);
    for c in cols {
        let (x, y) = s.world.col_xy(c);
        assert!(
            (x as i64 - hx as i64).abs() <= r + 2 && (y as i64 - hy as i64).abs() <= r + 2,
            "founders settled at {x},{y}, far from the tended patch at {hx},{hy}"
        );
    }
    assert!(settled(&s) > at_start);
}

#[test]
fn waiting_species_say_what_they_need() {
    let mut s = Sim::new(tended_data(), 3, Start::OpenOcean);
    for _ in 0..2 * s.ticks_per_season() {
        s.step();
    }
    let idle = s.waiting();
    assert!(!idle.is_empty(), "nobody is scouting an open sea");
    assert!(
        idle.iter().all(|w| w.wait == Wait::Tending),
        "an untended sea should only ask for tending: {idle:?}"
    );
    let home = s.home_col();
    for _ in 0..s.ticks_per_season() {
        s.glory = s.glory.max(100.0);
        let _ = s.queue(Command {
            power: Power::StirCurrents,
            col: home,
        });
        s.step();
    }
    let tended = s.waiting();
    assert!(
        tended.iter().any(|w| w.wait != Wait::Tending),
        "tending changed nothing: {tended:?}"
    );
    // Sorted nearest to arriving first.
    let rank = |w: &Waiting| match w.wait {
        Wait::Coming => 2,
        Wait::Food(_) => 1,
        Wait::Tending => 0,
    };
    assert!(tended.windows(2).all(|p| rank(&p[0]) >= rank(&p[1])));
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
fn unlocks_naming_unknown_things_are_rejected() {
    let mut d = data();
    d.powers.proteus.unlock = Unlock::Any(vec![Unlock::Species("selkie".into())]);
    assert!(matches!(
        data::validate(&d),
        Err(data::DataError::BadUnlock { .. })
    ));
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
    s.cooldowns = vec![0; sim::Power::COUNT];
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
    s.glory = 1000.0;
    assert!(matches!(
        s.check_command(&Command {
            power: Power::RaiseSeabed,
            col
        }),
        Err(CommandError::Locked)
    ));
    s.unlocked = vec![true; Power::COUNT];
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
        s.cooldowns = vec![0; sim::Power::COUNT];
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
    s.cooldowns = vec![0; sim::Power::COUNT];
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
    let swordfish = s.species_index("swordfish").unwrap();
    // Plenty of krill is not enough on its own.
    s.rules[krill].state = SpeciesState::Established;
    assert!(!s.tier_gate_open(whale));
    // The tier below has to be on the same route: a coastal sea lion does not
    // open the gate for an open-water whale.
    s.rules[seal].state = SpeciesState::Established;
    assert!(!s.tier_gate_open(whale));
    s.rules[swordfish].state = SpeciesState::Established;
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
        *s.world.pop_mut(floor, gren) = 60.0;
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

/// A sim with every power unlocked and plenty of Glory.
fn unlocked_sim(start: Start) -> Sim {
    let mut s = Sim::new(data(), 11, start);
    s.unlocked = vec![true; Power::COUNT];
    s.glory = 10_000.0;
    s
}

fn deep_col(s: &Sim) -> usize {
    (0..s.world.columns.len())
        .find(|&c| s.world.columns[c].depth > 2000.0)
        .unwrap()
}

#[test]
fn only_the_basic_powers_are_open_at_the_start() {
    let mut s = Sim::new(data(), 5, Start::Kelp);
    for p in Power::ALL {
        assert_eq!(s.is_unlocked(p), Power::BASIC.contains(&p), "{p:?}");
    }
    // Using the three first powers completes "Flex a little", and Aeolus grants Halcyon days.
    s.glory = 1000.0;
    let col = deep_col(&s);
    for p in Power::BASIC {
        s.queue(Command { power: p, col }).unwrap();
    }
    s.step();
    s.step();
    assert!(s.is_unlocked(Power::HalcyonDays));
    assert!(s.drain_events().contains(&SimEvent::PowerUnlocked {
        power: Power::HalcyonDays
    }));
    assert!(!s.is_unlocked(Power::Proteus));
}

#[test]
fn tier_and_species_keys_unlock_powers() {
    let mut s = Sim::new(data(), 5, Start::Kelp);
    let seal = s.species_index("harbor_seal").unwrap();
    s.rules[seal].state = SpeciesState::Established;
    s.step();
    // Proteus is the seal's species key; a seal is also tier 4, so the tier keys open too.
    assert!(s.is_unlocked(Power::Proteus));
    assert!(s.is_unlocked(Power::RaiseSeabed));
    assert!(
        !s.is_unlocked(Power::SpringTide),
        "needs Stir the currents used 8 times"
    );
    s.power_uses[Power::StirCurrents.index()] = 8;
    s.step();
    assert!(s.is_unlocked(Power::SpringTide));
}

#[test]
fn halcyon_days_only_in_winter_and_it_stops_storms() {
    let mut s = unlocked_sim(Start::Kelp);
    let col = deep_col(&s);
    assert_eq!(s.season(), Season::Spring);
    assert!(matches!(
        s.check_command(&Command {
            power: Power::HalcyonDays,
            col
        }),
        Err(CommandError::WrongSeason(Season::Winter))
    ));
    s.tick = 3 * s.ticks_per_season();
    s.world.columns[col].storm_ticks = 4;
    s.queue(Command {
        power: Power::HalcyonDays,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    assert_eq!(s.world.columns[col].storm_ticks, 0);
    assert!(s.world.columns[col].calm_ticks > 0);
    // Force a storm everywhere at the season's end: the calm patch is spared.
    s.forecast = Some(Weather {
        storms: vec![true; 1000],
        heatwave: false,
        dead_zone: None,
    });
    s.run(s.ticks_per_season());
    assert_eq!(s.world.columns[col].storm_ticks, 0);
    assert!(s.world.columns.iter().any(|c| c.storm_ticks > 0));
}

#[test]
fn spring_tide_needs_new_or_full_moon_and_mixes_the_shelf() {
    let mut s = unlocked_sim(Start::Kelp);
    let shelf = (0..s.world.columns.len())
        .find(|&c| {
            s.world.cells[World::cell_index(c, 0)].exists
                && !s.world.cells[World::cell_index(c, 1)].exists
        })
        .unwrap();
    s.tick = 1;
    assert_eq!(s.moon_phase(), MoonPhase::Waxing);
    assert!(matches!(
        s.check_command(&Command {
            power: Power::SpringTide,
            col: shelf
        }),
        Err(CommandError::NeedsSpringTide)
    ));
    s.tick = 2;
    assert_eq!(s.moon_phase(), MoonPhase::Full);
    let before = {
        let mut t = s.clone();
        t.step();
        t.world.columns[shelf].upwelling
    };
    s.queue(Command {
        power: Power::SpringTide,
        col: shelf,
    })
    .unwrap();
    s.step();
    assert!(s.world.columns[shelf].upwelling > before + 0.5);
}

#[test]
fn serpentine_vents_never_die() {
    let mut s = unlocked_sim(Start::Seeps);
    let col = deep_col(&s);
    s.queue(Command {
        power: Power::SerpentineVent,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    assert!(matches!(
        s.check_command(&Command {
            power: Power::SerpentineVent,
            col
        }),
        Err(CommandError::OnCooldown { .. } | CommandError::VentHere)
    ));
    s.run(s.ticks_per_season() * 4 * 50 + 1);
    let v = s.world.vents.iter().find(|v| v.col == col).unwrap();
    assert!(v.active && v.serpentine);
    assert!((v.output - s.data.powers.serpentine_vent.magnitude).abs() < 1e-9);
    assert!(s.stats.col_sulfide[col] > 0.0);
}

#[test]
fn shrugging_the_shelf_sends_mud_downslope() {
    let mut s = unlocked_sim(Start::Kelp);
    let col = (0..s.world.columns.len())
        .find(|&c| {
            s.world.columns[c].depth < 300.0
                && s.world
                    .within(c, 1)
                    .iter()
                    .any(|&(k, _)| s.world.columns[k].depth > s.world.columns[c].depth + 100.0)
        })
        .expect("a shelf edge");
    let flat = (0..s.world.columns.len())
        .find(|&c| {
            s.world
                .within(c, 1)
                .iter()
                .all(|&(k, _)| s.world.columns[k].depth <= s.world.columns[c].depth + 100.0)
        })
        .unwrap();
    assert!(matches!(
        s.check_command(&Command {
            power: Power::ShrugShelf,
            col: flat
        }),
        Err(CommandError::NoSlope)
    ));
    s.world.cells[World::cell_index(col, SEAFLOOR)].detritus = 100.0;
    let deep_detritus = |s: &Sim| -> f64 {
        s.world
            .within(col, 1)
            .iter()
            .filter(|&&(k, _)| k != col)
            .map(|&(k, _)| s.world.cells[World::cell_index(k, SEAFLOOR)].detritus)
            .sum()
    };
    let before = deep_detritus(&s);
    s.queue(Command {
        power: Power::ShrugShelf,
        col,
    })
    .unwrap();
    s.apply_pending_for_test();
    assert!(s.world.cells[World::cell_index(col, SEAFLOOR)].detritus < 25.0);
    assert!(deep_detritus(&s) >= before + 80.0);
}

#[test]
fn aeolus_winds_upwell_one_half_of_the_map() {
    let mut s = unlocked_sim(Start::OpenOcean);
    let w = s.world.width;
    let west = s.world.col_index(1, 3);
    let east = s.world.col_index(w - 2, 3);
    let mut calm = s.clone();
    s.queue(Command {
        power: Power::AeolusWinds,
        col: west,
    })
    .unwrap();
    s.step();
    calm.step();
    assert!(s.world.columns[west].upwelling > calm.world.columns[west].upwelling);
    assert!(s.world.columns[east].upwelling <= calm.world.columns[east].upwelling);
    s.run(s.ticks_per_season() * 4);
    assert!(s.wind.is_none());
}

#[test]
fn conch_song_speeds_up_attraction() {
    let mut s = unlocked_sim(Start::OpenOcean);
    s.run(s.ticks_per_season() * 4);
    let mut sung = s.clone();
    // Sing everywhere so whichever patch is best is covered.
    for c in &mut sung.world.columns {
        c.song_ticks = 1000;
    }
    s.run(s.ticks_per_season());
    sung.run(s.ticks_per_season());
    let count = |s: &Sim| -> f64 {
        s.rules
            .iter()
            .map(|r| match r.state {
                SpeciesState::Eligible => r.attraction,
                _ => 10.0,
            })
            .sum()
    };
    assert!(count(&sung) > count(&s));
}

#[test]
fn proteus_foretells_the_next_seasons_storms() {
    let mut s = unlocked_sim(Start::Kelp);
    let col = deep_col(&s);
    s.run(s.ticks_per_season() + 2);
    s.drain_events();
    s.queue(Command {
        power: Power::Proteus,
        col,
    })
    .unwrap();
    s.step();
    let prophecy = s
        .drain_events()
        .into_iter()
        .find_map(|e| match e {
            SimEvent::Prophecy(p) => Some(p),
            _ => None,
        })
        .expect("Proteus speaks");
    let left = s.ticks_per_season() - s.tick % s.ticks_per_season();
    s.run(left);
    let storm = s.drain_events().into_iter().find_map(|e| match e {
        SimEvent::Storm { col } => Some(col),
        _ => None,
    });
    // Triton reports the first storm block; Proteus named them all.
    assert_eq!(storm, prophecy.storms.first().copied());
}

#[test]
fn challenges_follow_the_start() {
    let reef = Sim::new(data(), 1, Start::Reef);
    let ids = |s: &Sim| -> Vec<String> {
        s.active_goals()
            .iter()
            .map(|&g| s.data.goals[g].id.clone())
            .collect()
    };
    // No vents on a reef start, so the vent challenges stay out of the way.
    for id in ids(&reef) {
        let g = reef.data.goals.iter().find(|g| g.id == id).unwrap();
        assert!(
            g.starts.is_empty() || g.starts.contains(&Start::Reef),
            "{id}"
        );
    }
    assert!(ids(&reef).contains(&"parrotfish".to_string()));
    let vents = Sim::new(data(), 1, Start::Vents);
    assert!(ids(&vents).contains(&"second_vent".to_string()));
    // Every start has a challenge of its own.
    for start in [
        Start::Vents,
        Start::Seeps,
        Start::OpenOcean,
        Start::Kelp,
        Start::Reef,
        Start::WhaleFall,
    ] {
        let s = Sim::new(data(), 1, start);
        assert!(
            s.data.goals.iter().any(|g| g.starts == vec![start]),
            "{start:?}"
        );
    }
}

#[test]
fn a_goal_further_down_the_list_still_counts() {
    let mut s = Sim::new(data(), 1, Start::Kelp);
    let otter = s.species_index("sea_otter").unwrap();
    s.rules[otter].state = SpeciesState::Established;
    let g = s.data.goals.iter().position(|g| g.id == "otters").unwrap();
    assert!(!s.active_goals().contains(&g), "not shown yet");
    s.run(13);
    assert!(
        s.goals_done[g],
        "met goals pay out even before they are shown"
    );
}

#[test]
fn prey_refuge_keeps_a_grazed_mat_alive() {
    // Starve-proof grazers on a tiny bacterial mat: without a refuge they strip it bare.
    let run = |refuge: f64| {
        let mut d = data();
        d.world.prey_refuge = refuge;
        let mut s = Sim::new(d, 3, Start::Vents);
        let bact = s.species_index("sulfur_bacteria").unwrap();
        let limpet = s.species_index("vent_limpet").unwrap();
        let cells: Vec<usize> = (0..s.world.n_cells())
            .filter(|&c| s.world.pop(c, bact) > 0.0)
            .collect();
        for &c in &cells {
            *s.world.pop_mut(c, limpet) += 50.0;
        }
        s.run(13);
        cells.iter().map(|&c| s.world.pop(c, bact)).sum::<f64>()
    };
    let bare = run(0.0);
    let kept = run(0.03);
    assert!(kept > bare, "refuge {kept} vs none {bare}");
    assert!(kept > 1.0);
}

#[test]
fn tritons_conch_arrives_with_the_first_animals() {
    let mut s = Sim::new(data(), 5, Start::OpenOcean);
    assert!(!s.is_unlocked(Power::TritonsConch));
    let copepods = s.species_index("copepods").unwrap();
    s.rules[copepods].state = SpeciesState::Established;
    s.step();
    assert!(s.is_unlocked(Power::TritonsConch));
}

// ---------- Endgames and whale falls ----------

fn settle(sim: &mut Sim, id: &str) {
    let s = sim.species_index(id).expect("species exists");
    sim.rules[s].state = SpeciesState::Established;
}

#[test]
fn whale_fall_start_has_a_carcass_and_bone_mats() {
    let sim = Sim::new(data(), 1, Start::WhaleFall);
    assert_eq!(sim.world.carcasses.len(), 1);
    let col = sim.world.carcasses[0].col;
    assert!(
        sim.world.columns[col].depth > 3000.0,
        "lands on the abyssal plain"
    );
    let b = sim.species_index("whalefall_bacteria").unwrap();
    assert_eq!(sim.rules[b].state, SpeciesState::Established);
    assert!(sim.world.total(b) > 0.0);
    assert_eq!(sim.world.fall_distance[col], 0);
}

#[test]
fn whale_fall_feeds_scavengers_then_sulfide_then_goes_bare() {
    let d = data();
    let cfg = d.endgames.whale_fall.clone();
    let tps = d.world.ticks_per_season;
    let mut sim = Sim::new(d, 3, Start::OpenOcean);
    let col = sim.world.ridge_column();
    sim.sink_carcass_for_test(col, 1.0);
    let floor = World::cell_index(col, SEAFLOOR);
    sim.run(tps as u64);
    assert_eq!(
        sim.world.carcasses[0].stage(&cfg, tps).0,
        endgame::FallStage::Scavengers
    );
    assert!(sim.world.cells[floor].detritus > 0.0);
    let (a, b, _) = cfg.stage_seasons;
    sim.run(((a + b + 2) * tps) as u64);
    assert_eq!(
        sim.world.carcasses[0].stage(&cfg, tps).0,
        endgame::FallStage::Sulfide
    );
    // Last season's sulfide from this zone (mats may already be eating it).
    assert!(sim.local.sulfide[1][col] > 10.0);
    let (_, _, c) = cfg.stage_seasons;
    sim.run((c * tps) as u64);
    assert_eq!(
        sim.world.carcasses[0].stage(&cfg, tps).0,
        endgame::FallStage::Reef
    );
    assert_eq!(
        sim.world.fall_distance[col],
        u32::MAX,
        "bare bones feed nothing"
    );
    sim.run(((cfg.reef_seasons + 1) * tps) as u64);
    assert!(sim.world.carcasses.is_empty(), "buried in the end");
}

#[test]
fn whale_fall_species_establish_on_the_start_carcass() {
    let mut sim = Sim::new(data(), 2, Start::WhaleFall);
    let tps = sim.ticks_per_season();
    sim.run(tps * 40);
    let settled: Vec<&str> = ["osedax", "whalefall_amphipod", "whalefall_mussel"]
        .into_iter()
        .filter(|id| sim.rules[sim.species_index(id).unwrap()].state == SpeciesState::Established)
        .collect();
    let states: Vec<_> = ["osedax", "whalefall_amphipod", "whalefall_mussel"]
        .into_iter()
        .map(|id| sim.rules[sim.species_index(id).unwrap()].clone())
        .collect();
    assert!(settled.len() >= 2, "only {settled:?} settled: {states:#?}");
}

#[test]
fn settled_whales_dying_naturally_sink_as_carcasses() {
    let mut d = data();
    d.endgames.whale_fall.carcass_species = vec!["bluefin_tuna".into()];
    d.endgames.whale_fall.biomass_per_carcass = 0.5;
    let mut sim = Sim::new(d, 4, Start::OpenOcean);
    let s = sim.species_index("bluefin_tuna").unwrap();
    assert!(sim.is_whale(s));
    assert!(!sim.whale_settled());
    settle(&mut sim, "bluefin_tuna");
    assert!(sim.whale_settled());
    // Put a school in one column so the carcass has somewhere to sink.
    let col = sim.world.ridge_column();
    *sim.world.pop_mut(World::cell_index(col, 0), s) = 50.0;
    let tps = sim.ticks_per_season();
    sim.run(tps);
    assert!(!sim.world.carcasses.is_empty(), "no carcass sank");
}

#[test]
fn endgame_is_won_once_its_apex_animals_settle() {
    let mut d = data();
    d.endgames.endgames[0].needs = vec![
        vec!["grenadier".into()],
        vec!["bluefin_tuna".into(), "leatherback".into()],
    ];
    let reward = d.endgames.endgames[0].reward;
    let mut sim = Sim::new(d, 5, Start::Vents);
    sim.step();
    assert!(!sim.endgame_won(0));
    settle(&mut sim, "grenadier");
    sim.step();
    assert_eq!(sim.endgame_progress(0), (1, 2));
    assert!(!sim.endgame_won(0));
    settle(&mut sim, "leatherback");
    sim.drain_events();
    let glory = sim.glory;
    sim.step();
    assert!(sim.endgame_won(0));
    assert!(sim.glory >= glory + reward - 1.0);
    assert!(
        sim.drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::EndgameWon { endgame: 0 }))
    );
    // Won for good, paid once.
    let glory = sim.glory;
    sim.step();
    assert!(sim.glory < glory + reward);
}

#[test]
fn capstone_needs_a_top_predator_in_every_route() {
    let mut d = data();
    let cap = d
        .endgames
        .endgames
        .iter()
        .position(|e| e.every_route_tier.is_some())
        .unwrap();
    d.endgames.endgames[cap].needs = vec![vec!["leatherback".into()]];
    d.endgames.endgames[cap].every_route_tier = Some(4);
    let mut sim = Sim::new(d, 6, Start::OpenOcean);
    settle(&mut sim, "leatherback");
    settle(&mut sim, "bluefin_tuna");
    settle(&mut sim, "grenadier");
    sim.step();
    assert!(!sim.endgame_won(cap), "no coastal top predator yet");
    assert_eq!(sim.endgame_progress(cap), (3, 4));
    settle(&mut sim, "reef_shark");
    sim.step();
    assert!(sim.endgame_won(cap));
}

#[test]
fn laurels_add_starting_glory() {
    let mut sim = Sim::new(data(), 7, Start::Vents);
    let g = sim.glory;
    sim.grant_laurels(2);
    assert!((sim.glory - g - 2.0 * sim.data.endgames.laurel_glory).abs() < 1e-9);
}

#[test]
fn branch_routes() {
    assert_eq!(Branch::WhaleFall.route(), Route::Deep);
    assert_eq!(Branch::Seeps.route(), Route::Deep);
    assert_eq!(Branch::OpenOcean.route(), Route::OpenWater);
    assert_eq!(Branch::Reef.route(), Route::Coastal);
}

/// Endgames and whale falls name the tier 5 and 6 roster. Until it is in the data, skip.
#[test]
fn endgame_species_exist_once_apex_species_are_in() {
    let d = data();
    if !d.species.iter().any(|s| s.tier >= 6) {
        return;
    }
    for e in &d.endgames.endgames {
        for id in e.needs.iter().flatten() {
            assert!(
                d.species.iter().any(|s| &s.id == id),
                "{}: unknown {id}",
                e.id
            );
        }
    }
    for id in &d.endgames.whale_fall.carcass_species {
        assert!(
            d.species.iter().any(|s| &s.id == id),
            "carcass species {id}"
        );
    }
}

#[test]
fn save_round_trip_keeps_carcasses_and_endgames() {
    let mut sim = Sim::new(data(), 8, Start::WhaleFall);
    sim.run(30);
    sim.endgames_won = vec![true, false, false, false];
    let bytes = sim.save();
    let back = Sim::load(&bytes, data()).unwrap();
    assert_eq!(back.world.carcasses, sim.world.carcasses);
    assert_eq!(back.endgames_won, sim.endgames_won);
    assert_eq!(back.world.fall_distance, sim.world.fall_distance);
}

// ---- Achievements ----

use sim::achievements::{AchievementKind, AchievementRecord};

/// A fresh game with nothing settled, so tests control what counts.
fn empty_game(d: &GameData, start: Start) -> Sim {
    let mut sim = Sim::new(d.clone(), 3, start);
    for r in &mut sim.rules {
        r.state = SpeciesState::Locked;
    }
    sim
}

fn ach_index(d: &GameData, id: &str) -> usize {
    d.achievements.iter().position(|a| a.id == id).expect(id)
}

#[test]
fn achievements_load_with_unique_ids() {
    let d = data();
    assert!(d.achievements.len() >= 30);
    let mut bad = d.clone();
    bad.achievements.push(bad.achievements[0].clone());
    assert!(matches!(
        data::validate(&bad),
        Err(data::DataError::BadAchievement(_))
    ));
    let mut bad = d.clone();
    bad.achievements[0].kind = AchievementKind::Species("selkie".into());
    assert!(data::validate(&bad).is_err());
}

#[test]
fn achievements_unlock_once_and_count_species_across_games() {
    let d = data();
    let mut rec = AchievementRecord::default();
    let mut sim = empty_game(&d, Start::Vents);
    assert!(rec.observe(&d.achievements, &sim, None, 1).is_empty());
    // Settle the first producer by hand.
    let s = 0;
    sim.rules[s].state = SpeciesState::Established;
    let ev = SimEvent::Established { species: s };
    let got = rec.observe(&d.achievements, &sim, Some(&ev), 7);
    assert!(got.contains(&ach_index(&d, "first_settler")));
    assert_eq!(rec.unlocked["first_settler"], 7);
    // Never twice.
    assert!(
        !rec.observe(&d.achievements, &sim, Some(&ev), 8)
            .contains(&ach_index(&d, "first_settler"))
    );
    // A second game adds to the same species count.
    let mut other = empty_game(&d, Start::OpenOcean);
    other.rules[1].state = SpeciesState::Established;
    rec.observe(&d.achievements, &other, None, 9);
    assert_eq!(rec.species_settled.len(), 2);
    let (have, need) = rec
        .progress(&d.achievements[ach_index(&d, "species_25")], &d, None)
        .unwrap();
    assert_eq!((have, need), (2, 25));
}

#[test]
fn prank_achievements() {
    let d = data();
    let mut rec = AchievementRecord::default();
    let sim = empty_game(&d, Start::Kelp);
    let mut got = Vec::new();
    for (i, p) in d.gods.pranks.iter().enumerate() {
        let god = d.gods.gods.iter().position(|g| g.id == p.god).unwrap();
        let ev = SimEvent::Prank {
            prank: i,
            god,
            col: 0,
            first: true,
            glory: 1.0,
        };
        got.extend(rec.observe(&d.achievements, &sim, Some(&ev), 1));
    }
    for id in ["first_prank", "pranks_ten", "pranks_all", "prank_every_god"] {
        assert!(got.contains(&ach_index(&d, id)), "{id}");
    }
    let def = &d.achievements[ach_index(&d, "pranks_all")];
    let n = d.gods.pranks.len();
    assert_eq!(rec.progress(def, &d, None), Some((n, n)));
    let got = rec.observe(
        &d.achievements,
        &sim,
        Some(&SimEvent::Offering {
            god: 0,
            glory: 25.0,
        }),
        1,
    );
    assert!(got.contains(&ach_index(&d, "offering")));
}

#[test]
fn achievement_events_and_start_filters() {
    let d = data();
    let mut rec = AchievementRecord::default();
    let mut sim = empty_game(&d, Start::Kelp);
    let got = rec.observe(
        &d.achievements,
        &sim,
        Some(&SimEvent::WhaleFall { col: 0 }),
        1,
    );
    assert!(got.contains(&ach_index(&d, "whale_fall_seen")));
    let got = rec.observe(
        &d.achievements,
        &sim,
        Some(&SimEvent::Returned { species: 0 }),
        1,
    );
    assert!(got.contains(&ach_index(&d, "comeback")));
    // A tier-3 species settled in a kelp game counts for kelp, not vents.
    let t3 = d.species.iter().position(|s| s.tier == 3).unwrap();
    sim.rules[t3].state = SpeciesState::Established;
    let got = rec.observe(&d.achievements, &sim, None, 1);
    assert!(got.contains(&ach_index(&d, "kelp_tier_3")));
    assert!(got.contains(&ach_index(&d, "tier_3")));
    assert!(!rec.is_unlocked("vents_tier_3"));
}

#[test]
fn returning_species_send_returned() {
    let d = data();
    let mut sim = Sim::new(d, 3, Start::Vents);
    sim.run(13 * 40);
    let events: Vec<SimEvent> = sim.drain_events();
    // Every Returned follows an Established for the same species.
    for (i, e) in events.iter().enumerate() {
        if let SimEvent::Returned { species } = e {
            assert!(matches!(events[i - 1], SimEvent::Established { species: s } if s == *species));
        }
    }
}

#[test]
fn apex_and_endgame_achievements_can_be_earned() {
    let d = data();
    for t in [5u8, 6] {
        assert!(d.species.iter().any(|s| s.tier == t), "no tier {t} species");
    }
    let mut rec = AchievementRecord::default();
    let mut sim = empty_game(&d, Start::OpenOcean);
    let t6 = d.species.iter().position(|s| s.tier == 6).unwrap();
    sim.rules[t6].state = SpeciesState::Established;
    let got = rec.observe(&d.achievements, &sim, None, 1);
    assert!(got.contains(&ach_index(&d, "tier_6")));
    for (i, e) in d.endgames.endgames.iter().enumerate() {
        let got = rec.observe(
            &d.achievements,
            &sim,
            Some(&SimEvent::EndgameWon { endgame: i }),
            2,
        );
        assert!(
            got.contains(&ach_index(&d, &format!("endgame_{}", e.id))),
            "{}",
            e.id
        );
    }
    assert!(rec.is_unlocked("all_laurels"));
}
// ---------- Visiting gods and pranks ----------

/// Every god always answers its trigger, so tests don't depend on the dice.
fn eager_gods() -> GameData {
    let mut d = data();
    for g in &mut d.gods.gods {
        g.chance = 1.0;
    }
    // However empty the sea.
    d.gods.crowd_min = 1.0;
    d.gods.crowd_max = 1.0;
    d
}

#[test]
fn pranks_name_real_species_and_gods() {
    let d = data();
    assert!(d.gods.gods.len() >= 6);
    assert!(d.gods.pranks.len() >= 13);
    let mut bad = d.clone();
    bad.gods.pranks[0].species = "kraken".into();
    assert!(data::validate(&bad).is_err());
    let mut bad = d.clone();
    bad.gods.pranks[0].god = "cthulhu".into();
    assert!(data::validate(&bad).is_err());
    let mut bad = d.clone();
    bad.gods.gods[0]
        .when
        .push(sim::gods::Trigger::Settled("kraken".into()));
    assert!(data::validate(&bad).is_err());
}

/// The whole cast of twelve is there, and every god can be pranked.
#[test]
fn all_twelve_gods_have_pranks() {
    let d = data();
    assert_eq!(d.gods.gods.len(), 12);
    for g in &d.gods.gods {
        assert!(
            d.gods.pranks.iter().any(|p| p.god == g.id),
            "{} has no prank",
            g.id
        );
        assert!(g.meddle.is_some(), "{} has no meddle", g.id);
    }
}

/// A god called to empty water drifts toward the nearest life rather than hovering over nothing.
#[test]
fn gods_drift_from_empty_water_to_life() {
    let mut d = eager_gods();
    d.gods.gods.retain(|g| g.id == "zeus");
    let mut s = Sim::new(d, 3, Start::Vents);
    s.run(s.ticks_per_season() * 8);
    let cols = s.world.columns.len();
    let empty = (0..cols)
        .min_by(|&a, &b| animals_near(&s, a, 1).total_cmp(&animals_near(&s, b, 1)))
        .unwrap();
    assert!(animals_near(&s, empty, 1) < s.data.gods.min_life);
    s.olympus.visit = None;
    s.olympus.quiet = 0;
    let from = s.events.len();
    s.events.push(SimEvent::Storm { col: empty });
    s.olympus_step_for_tests(from);
    let v = s.olympus.visit.as_ref().expect("Zeus comes for the storm");
    assert_ne!(v.col, empty);
    assert!(
        animals_near(&s, v.col, 1) >= s.data.gods.min_life,
        "Zeus hovers where there's life"
    );
}

/// The more species have settled, the likelier a visit.
#[test]
fn busier_seas_draw_more_visits() {
    let mut s = Sim::new(data(), 3, Start::Vents);
    let quiet = s.crowd();
    for i in 0..s.data.species.len() {
        s.rules[i].state = SpeciesState::Established;
    }
    let busy = s.crowd();
    assert!(quiet < 1.0 && busy > quiet, "{quiet} -> {busy}");
    assert!(busy <= s.data.gods.crowd_max);
}

/// A species settling brings the god that waits for it, but a picky god stays home until
/// one of its pranksters lives in the sea.
#[test]
fn settling_brings_a_picky_god_only_with_a_prankster() {
    let mut d = eager_gods();
    // Only Athena may come, so nobody else takes the visit.
    d.gods.gods.retain(|g| g.id == "athena");
    let athena_waits_for = |s: &Sim| {
        s.data.gods.gods[0]
            .when
            .iter()
            .any(|t| *t == sim::gods::Trigger::Settled("vent_octopus".into()))
    };
    let mut s = Sim::new(d, 3, Start::Vents);
    assert!(athena_waits_for(&s));
    let octo = s.species_index("vent_octopus").unwrap();
    let from = s.events.len();
    s.events.push(SimEvent::Established { species: octo });
    s.olympus_step_for_tests(from);
    assert!(s.olympus.visit.is_none(), "no prankster settled yet");
    settle(&mut s, "vent_octopus");
    let from = s.events.len();
    s.events.push(SimEvent::Established { species: octo });
    s.olympus_step_for_tests(from);
    assert!(s.olympus.visit.is_some(), "Athena comes to see the octopus");
}

/// Each new meddle does what its god's text says.
#[test]
fn new_meddles_land() {
    let d = data();
    let god = |id: &str| d.gods.gods.iter().position(|g| g.id == id).unwrap();
    let (aeolus, hermes, aphrodite, proteus) = (
        god("aeolus"),
        god("hermes"),
        god("aphrodite"),
        god("proteus"),
    );
    let mut s = Sim::new(d.clone(), 5, Start::OpenOcean);
    let col = (0..s.world.columns.len())
        .find(|&c| s.world.cells[World::cell_index(c, 0)].exists)
        .unwrap();
    s.world.columns[col].storm_ticks = 3;
    s.meddle(aeolus, col);
    assert_eq!(s.world.columns[col].storm_ticks, 0);
    assert!(
        s.world.columns[col].calm_ticks > 0,
        "Aeolus ties up the winds"
    );
    s.meddle(hermes, col);
    assert!(
        s.world.columns[col].stir_ticks > 0,
        "Hermes stirs up a wind"
    );
    let iron = s.world.cells[World::cell_index(col, 0)].iron;
    s.meddle(aphrodite, col);
    assert!(
        s.world.cells[World::cell_index(col, 0)].iron > iron,
        "dust brings iron"
    );
    // Proteus: the mud in the water slides down to the seafloor (or the deep next door).
    let top = World::cell_index(col, 0);
    s.world.cells[top].detritus = 10.0;
    let total = |s: &Sim| -> f64 {
        s.world
            .within(col, 2)
            .iter()
            .map(|&(c, _)| {
                (0..sim::world::SLOTS)
                    .map(|k| s.world.cells[World::cell_index(c, k)].detritus)
                    .sum::<f64>()
            })
            .sum()
    };
    let before = total(&s);
    s.meddle(proteus, col);
    assert!(s.world.cells[top].detritus < 10.0, "the mud moves");
    assert!(
        (total(&s) - before).abs() < 1e-6,
        "nothing is lost on the way"
    );
}

/// Earth-shake brings Hephaestus; a settled yeti crab next to him schemes; the okay pays.
fn hephaestus_visit() -> (Sim, usize) {
    let mut s = Sim::new(eager_gods(), 3, Start::Vents);
    s.glory = 1000.0;
    let col = s.world.ridge_column();
    let yeti = s.species_index("yeti_crab").unwrap();
    settle(&mut s, "yeti_crab");
    let cell = World::cell_index(col, sim::SEAFLOOR);
    *s.world.pop_mut(cell, yeti) = 5.0;
    let target = (0..s.world.columns.len())
        .find(|&c| {
            c != col && !s.world.vents.iter().any(|v| v.col == c) && {
                let (x, y) = s.world.col_xy(c);
                let (vx, vy) = s.world.col_xy(col);
                x.abs_diff(vx) == 1 && y == vy
            }
        })
        .unwrap();
    s.apply_now(Command {
        power: Power::EarthShake,
        col: target,
    })
    .unwrap();
    (s, col)
}

#[test]
fn earth_shake_brings_hephaestus_and_a_prankster_schemes() {
    let (mut s, col) = hephaestus_visit();
    let events = s.drain_events();
    let heph = s.god_index("hephaestus").unwrap();
    assert!(events.contains(&SimEvent::GodVisits {
        god: heph,
        col: s.olympus.visit.as_ref().unwrap().col
    }));
    let (prank, at, _) = s.ready_prank().expect("the yeti crab is scheming");
    assert_eq!(s.data.gods.pranks[prank].species, "yeti_crab");
    assert_eq!(at, col);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SimEvent::PrankReady { .. }))
    );

    // Nothing happens without the okay.
    let before = s.glory;
    s.step();
    assert!(s.ready_prank().is_some());

    assert!(s.approve_prank());
    let glory = s.data.gods.pranks[prank].glory;
    assert!(s.glory >= before + glory - 1e-9, "the prank pays its Glory");
    assert!(s.olympus.visit.is_none(), "the god storms off");
    assert_eq!(s.olympus.pranks_done[prank], 1);
    assert!(
        s.drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::Prank { first: true, .. }))
    );
    assert!(!s.approve_prank(), "nothing left to approve");
}

#[test]
fn an_ignored_god_goes_home_after_the_visit() {
    let (mut s, _) = hephaestus_visit();
    let heph = s.god_index("hephaestus").unwrap();
    s.drain_events();
    let ticks = s.data.gods.visit_ticks;
    let mut left = false;
    for _ in 0..ticks {
        s.step();
        left |= s.drain_events().contains(&SimEvent::GodLeft { god: heph });
    }
    assert!(left);
    assert!(s.olympus.visit.is_none());
    assert_eq!(s.olympus.pranks_done.iter().sum::<u32>(), 0);
}

#[test]
fn visits_survive_a_save() {
    let (mut s, col) = hephaestus_visit();
    s.approve_prank();
    s.stage_meddle(0, col, 4);
    let loaded = Sim::load(&s.save(), eager_gods()).unwrap();
    assert_eq!(loaded.olympus, s.olympus);
}

#[test]
fn proteus_foretells_seasonal_visitors() {
    let mut s = Sim::new(data(), 2, Start::Kelp);
    // Run to the last tick of autumn: winter (and Demeter) is next.
    let tps = s.ticks_per_season();
    while !(s.season() == Season::Autumn && (s.tick + 1).is_multiple_of(tps)) {
        s.step();
    }
    let demeter = s.god_index("demeter").unwrap();
    assert!(s.prophecy().visitors.contains(&demeter));
}

/// Two pranks on Hephaestus fill his grudge: a warned meddle lands and opens a vent.
#[test]
fn a_full_grudge_brings_a_warned_meddle() {
    let (mut s, col) = hephaestus_visit();
    let heph = s.god_index("hephaestus").unwrap();
    assert!(s.approve_prank());
    let one = s.data.gods.grudge_per_prank / s.data.gods.grudge_max;
    // Either the prank added its share, or Hephaestus swore revenge on the spot.
    assert!(s.grudge(heph) >= one.min(1.0) - 0.05);
    assert!(s.can_offer(heph));
    // Second prank: the meter fills.
    s.olympus.grudges[heph] = s.data.gods.grudge_max;
    s.drain_events();
    s.step();
    let (god, at, _) = s.plotted_meddle().expect("a meddle is plotted");
    assert_eq!((god, at), (heph, col));
    assert!(
        s.drain_events()
            .contains(&SimEvent::MeddleComing { god: heph, col })
    );
    assert!(s.prophecy().meddles.contains(&heph));
    let vents_before = s.world.vents.iter().filter(|v| v.active).count();
    let mut landed = false;
    for _ in 0..s.data.gods.warn_ticks {
        s.step();
        landed |= s
            .drain_events()
            .contains(&SimEvent::Meddle { god: heph, col });
    }
    assert!(landed);
    // The pranksters live on a vent, so the hammer cracks open the seabed next door.
    let near = s.world.within(col, s.data.gods.meddle_radius);
    assert!(
        s.world
            .vents
            .iter()
            .any(|v| v.active && v.col != col && near.iter().any(|&(c, _)| c == v.col))
    );
    assert!(s.world.vents.iter().filter(|v| v.active).count() > vents_before);
    assert_eq!(s.grudge(heph), 0.0);
    assert_eq!(s.olympus.meddles, 1);
}

#[test]
fn an_offering_calls_off_the_meddle() {
    let mut s = Sim::new(data(), 4, Start::OpenOcean);
    let zeus = s.god_index("zeus").unwrap();
    assert_eq!(s.make_offering(zeus), Err(sim::gods::OfferError::NotAngry));
    s.stage_meddle(zeus, 100, 5);
    s.glory = 1.0;
    assert!(matches!(
        s.make_offering(zeus),
        Err(sim::gods::OfferError::NotEnoughGlory { .. })
    ));
    s.glory = 100.0;
    s.make_offering(zeus).unwrap();
    // The offering may also finish the peace-offering challenge, which pays.
    let reward: f64 = (0..s.data.goals.len())
        .filter(|&g| s.goals_done[g])
        .map(|g| s.data.goals[g].reward)
        .sum();
    assert!((s.glory - (100.0 - s.offering_cost() + reward)).abs() < 1e-9);
    assert!(s.plotted_meddle().is_none());
    assert_eq!(s.grudge(zeus), 0.0);
    assert_eq!(s.olympus.offerings, 1);
    for _ in 0..10 {
        s.step();
        assert!(
            !s.drain_events()
                .iter()
                .any(|e| matches!(e, SimEvent::Meddle { .. }))
        );
    }
}

/// Each meddle does what it says on the tin.
#[test]
fn meddles_change_the_sea() {
    let mut s = Sim::new(data(), 5, Start::OpenOcean);
    let col = s.world.col_index(12, 12);
    let god = |s: &Sim, id: &str| s.god_index(id).unwrap();
    let surface = World::cell_index(col, 0);

    let before = s.world.cells[surface].nitrate;
    s.meddle(god(&s, "zeus"), col);
    assert!(
        s.world.cells[surface].nitrate > before + 1.0,
        "lightning fertilizes"
    );
    assert!(s.world.columns[col].storm_ticks > 0);

    s.meddle(god(&s, "helios"), col);
    assert!(s.world.columns[col].heat_bonus > 0.0);
    s.step();
    let warm = s.world.cells[surface].temperature;
    s.meddle(god(&s, "demeter"), col);
    s.step();
    assert!(
        s.world.cells[surface].temperature < warm - 3.0,
        "Demeter chills it"
    );

    s.meddle(god(&s, "selene"), col);
    assert!(s.world.columns[col].tide_ticks > 0);

    let floor = World::cell_index(col, sim::SEAFLOOR);
    s.world.cells[surface].detritus = 10.0;
    let below = s.world.cells[floor].detritus;
    s.meddle(god(&s, "hades"), col);
    assert!(s.world.cells[surface].detritus < 5.0);
    assert!(
        s.world.cells[floor].detritus > below + 5.0,
        "Hades drags it down"
    );
}

#[test]
fn prank_and_offering_challenges_count() {
    let mut s = Sim::new(data(), 6, Start::OpenOcean);
    let g = |s: &Sim, id: &str| s.data.goals.iter().position(|g| g.id == id).unwrap();
    let (first, peace) = (g(&s, "first_prank"), g(&s, "peace_offering"));
    assert_eq!(s.goal_progress(first), (0, 1));
    s.olympus.pranks_done = vec![0; s.data.gods.pranks.len()];
    s.olympus.pranks_done[0] = 1;
    assert_eq!(s.goal_progress(first), (1, 1));
    let zeus = s.god_index("zeus").unwrap();
    s.stage_meddle(zeus, 10, 5);
    s.glory = 100.0;
    s.make_offering(zeus).unwrap();
    assert!(s.goals_done[peace], "the offering finishes the challenge");
}

/// How often gods come and pranks get the chance, over a long unattended game. Run with
/// `cargo test -p sim --release -- --ignored --nocapture visit_rates`.
#[test]
#[ignore]
fn visit_rates() {
    let (mut all_visits, mut all_empty, mut all_pranks, mut all_meddles) = (0, 0, 0, 0);
    for start in [
        Start::Vents,
        Start::OpenOcean,
        Start::Kelp,
        Start::Reef,
        Start::Seeps,
        Start::Polar,
    ] {
        for seed in 7..11 {
            let mut s = Sim::new(data(), seed, start);
            let (mut visits, mut empty, mut ready, mut first_ready, mut meddles) =
                (0, 0, 0, None, 0);
            let (mut crowd, mut first_visit) = (0, None);
            for _ in 0..(s.ticks_per_season() * 60) {
                s.step();
                for e in s.drain_events() {
                    match e {
                        SimEvent::GodVisits { col, .. } => {
                            visits += 1;
                            first_visit.get_or_insert(s.tick / s.ticks_per_season());
                            crowd += s.established_count();
                            if animals_near(&s, col, 1) < 1.0 {
                                empty += 1;
                            }
                        }
                        SimEvent::PrankReady { .. } => {
                            ready += 1;
                            first_ready.get_or_insert(s.tick / s.ticks_per_season());
                            s.approve_prank();
                        }
                        SimEvent::Meddle { .. } => meddles += 1,
                        _ => {}
                    }
                }
            }
            all_visits += visits;
            all_empty += empty;
            all_pranks += ready;
            all_meddles += meddles;
            println!(
                "{start:?} seed {seed}: {visits} visits ({empty} empty, avg {:.1} species, first \
                 in season {first_visit:?}), \
                 {ready} pranks, first in season {first_ready:?}, {meddles} meddles, \
                 {} species at the end",
                crowd as f64 / visits.max(1) as f64,
                s.established_count()
            );
        }
    }
    println!(
        "all: {all_visits} visits ({all_empty} empty), {all_pranks} pranks, {all_meddles} meddles"
    );
}

/// Animal (non-producer) biomass within `r` zones of `col`.
fn animals_near(s: &Sim, col: usize, r: i32) -> f64 {
    let w = &s.world;
    w.within(col, r)
        .iter()
        .flat_map(|&(c, _)| (0..SLOTS).map(move |slot| World::cell_index(c, slot)))
        .map(|cell| {
            (0..w.n_species)
                .filter(|&sp| s.data.species[sp].role != Role::Producer)
                .map(|sp| w.pop(cell, sp))
                .sum::<f64>()
        })
        .sum()
}

// ---- World history ----

use sim::history::{MAX_SAMPLES, Mark};

#[test]
fn history_starts_with_the_world() {
    let s = Sim::new(data(), 3, Start::Vents);
    let h = &s.history;
    assert_eq!(h.start_tick, 0);
    assert_eq!(h.samples.len(), 1);
    assert_eq!(h.milestones[0].mark, Mark::Began(Start::Vents));
    let bacteria = s.species_index("sulfur_bacteria").unwrap();
    assert!(
        h.milestones
            .iter()
            .any(|m| m.mark == Mark::Settled(bacteria))
    );
}

#[test]
fn history_samples_each_season_and_logs_firsts_once() {
    let mut s = Sim::new(data(), 5, Start::Vents);
    let seasons = 40;
    s.run(s.ticks_per_season() * seasons);
    let h = &s.history;
    assert_eq!(h.samples.len() as u64, seasons + 1);
    assert!(h.samples.windows(2).all(|w| w[0].tick < w[1].tick));
    assert_eq!(h.samples.last().unwrap().pop.len(), s.data.species.len());
    // The last sample matches the world.
    let last = h.samples.last().unwrap();
    let totals = s.world.totals();
    for (a, b) in last.pop.iter().zip(&totals) {
        assert!((*a as f64 - b).abs() <= b.abs() * 1e-5 + 1e-6);
    }
    assert!(h.earned > 0.0, "the sea earned some Glory");
    // Something new arrived and settled in 40 seasons, and no species settled "first" twice.
    let settled: Vec<usize> = h
        .milestones
        .iter()
        .filter_map(|m| match m.mark {
            Mark::Settled(s) => Some(s),
            _ => None,
        })
        .collect();
    assert!(settled.len() > 1);
    let mut dedup = settled.clone();
    dedup.sort();
    dedup.dedup();
    assert_eq!(dedup.len(), settled.len());
    assert!(
        h.milestones
            .iter()
            .any(|m| matches!(m.mark, Mark::Arrived(_)))
    );
    assert!(h.milestones.windows(2).all(|w| w[0].tick <= w[1].tick));
}

#[test]
fn history_thins_out_but_keeps_the_whole_span() {
    let mut s = Sim::new(data(), 5, Start::OpenOcean);
    let tps = s.ticks_per_season();
    let mut h = s.history.clone();
    for season in 1..=(MAX_SAMPLES as u64 * 3) {
        s.tick = season * tps;
        h.sample(&s);
    }
    assert!(h.samples.len() <= MAX_SAMPLES);
    assert!(h.samples.len() > MAX_SAMPLES / 4);
    assert_eq!(h.samples.first().unwrap().tick, 0);
    assert_eq!(h.samples.last().unwrap().tick, MAX_SAMPLES as u64 * 3 * tps);
    assert!(h.every >= 2);
}

#[test]
fn history_survives_a_save() {
    let mut s = Sim::new(data(), 9, Start::Kelp);
    s.run(s.ticks_per_season() * 12);
    let back = Sim::load(&s.save(), data()).unwrap();
    assert_eq!(back.history, s.history);
    // Saving a long game's history stays small.
    assert!(s.save().len() < 2_000_000);
}

#[test]
fn saves_from_before_fractional_arrival_are_too_old() {
    let s = Sim::new(data(), 9, Start::Vents);
    let ids: Vec<String> = s.data.species.iter().map(|d| d.id.clone()).collect();
    let raw = postcard::to_allocvec(&(11u32, ids, &s, &s.history)).unwrap();
    let bytes = zstd::encode_all(raw.as_slice(), 3).unwrap();
    assert!(matches!(
        Sim::load(&bytes, data()),
        Err(sim::SaveError::TooOld(11))
    ));
}

#[test]
fn a_species_teetering_on_the_edge_is_one_timeline_entry() {
    let mut s = Sim::new(data(), 5, Start::Vents);
    let sp = 0;
    let tps = s.ticks_per_season();
    let mut h = s.history.clone();
    for season in 1..=6 {
        s.tick = season * tps;
        h.observe_for_test(
            &s,
            &[SimEvent::Collapsed {
                species: sp,
                cause: None,
            }],
        );
    }
    let count = |h: &sim::history::History| {
        h.milestones
            .iter()
            .filter(|m| m.mark == Mark::Collapsed(sp))
            .count()
    };
    assert_eq!(count(&h), 1);
    // A collapse long after the last one is news again.
    s.tick += sim::history::COLLAPSE_QUIET_SEASONS * tps;
    h.observe_for_test(
        &s,
        &[SimEvent::Collapsed {
            species: sp,
            cause: None,
        }],
    );
    assert_eq!(count(&h), 2);
}

#[test]
fn a_sea_code_starts_the_same_sea() {
    // What the game does with a typed code: set the map size, then start from its seed.
    let start = |code: &str| {
        let c = challenge::SeaCode::decode(code).unwrap();
        let mut d = data();
        d.world.width = c.size;
        d.world.height = c.size;
        Sim::new(d, c.seed, c.start)
    };
    let code = challenge::SeaCode::new(Start::Kelp, 24, 1_765_700_000)
        .unwrap()
        .encode();
    let (a, b) = (start(&code), start(&code.to_lowercase()));
    assert_eq!((a.start, a.world.width), (Start::Kelp, 24));
    assert_eq!(a.save(), b.save());
}

/// The Olympus Gazette prints a paper for every finished year, with the pranks, the gods'
/// revenge and the year's comings and goings, and nothing for a year still running.
#[test]
fn gazette_reports_each_year() {
    use sim::gazette::Story;
    use sim::history::Mark;
    let mut s = Sim::new(data(), 7, Start::Reef);
    assert!(s.gazette(1).is_none(), "year 1 isn't over yet");
    assert_eq!(s.latest_issue_year(), None);
    let years = 6;
    for _ in 0..(s.ticks_per_year() * years) {
        s.step();
        s.approve_prank();
    }
    assert_eq!(s.latest_issue_year(), Some(years as u32));
    assert!(s.gazette(years as u32 + 1).is_none());
    let mut pranks = 0;
    for y in 1..=years as u32 {
        let issue = s.gazette(y).expect("a paper for a finished year");
        assert_eq!(issue.year, y);
        assert!(!issue.stories.is_empty() && issue.stories.len() <= sim::gazette::MAX_STORIES);
        // One story of each kind at most.
        for (i, a) in issue.stories.iter().enumerate() {
            for b in &issue.stories[i + 1..] {
                assert_ne!(std::mem::discriminant(a), std::mem::discriminant(b));
            }
        }
        if y == 1 {
            assert!(issue.stories.contains(&Story::Began(Start::Reef)));
        }
        pranks += issue.grudges.iter().map(|g| g.pranked).sum::<u32>();
        if issue.grudges.iter().any(|g| g.pranked > 0) {
            assert!(issue.quote.is_some(), "year {y} had pranks but no quote");
        }
    }
    // Every prank is in exactly one year's paper.
    let marked = s
        .history
        .milestones
        .iter()
        .filter(|m| matches!(m.mark, Mark::Prank(_)))
        .count();
    assert!(marked > 0, "no pranks in six years of saying yes");
    assert_eq!(pranks as usize, marked);
}

/// A year with nothing in it still gets a paper: the quiet-year story.
#[test]
fn gazette_quiet_year() {
    let mut s = Sim::new(data(), 3, Start::Vents);
    s.run(s.ticks_per_year() * 2);
    s.history.milestones.clear();
    s.history.samples.clear();
    let issue = s.gazette(2).unwrap();
    assert_eq!(issue.stories, vec![sim::gazette::Story::Quiet]);
    assert!(issue.grudges.is_empty() && issue.quote.is_none());
}

/// The needs report adds up: over a season, a species' change in biomass is what it gained
/// minus what it lost, and every meter is between 0 and 1.
#[test]
#[allow(clippy::needless_range_loop)]
fn needs_report_adds_up() {
    let mut s = Sim::new(data(), 11, Start::Kelp);
    let tps = s.ticks_per_season();
    s.run(tps * 12);
    let before: Vec<f64> = (0..s.data.species.len())
        .map(|i| s.world.total(i))
        .collect();
    s.run(tps);
    let mut checked = 0;
    for sp in 0..s.data.species.len() {
        if s.rules[sp].state != SpeciesState::Established || before[sp] < 50.0 {
            continue;
        }
        let r = s.report(sp).expect("a settled species has a report");
        assert!(r.full_season);
        let lost: f64 = r.losses.iter().map(|l| l.1).sum();
        let change = s.world.total(sp) - before[sp];
        let gap = (change - (r.gained - lost)).abs();
        assert!(
            gap <= 0.02 * (r.gained + lost).max(1.0),
            "{}: change {change:.2}, gained {:.2}, lost {lost:.2}",
            s.data.species[sp].id,
            r.gained
        );
        for (need, v) in &r.needs {
            assert!((0.0..=1.0).contains(v), "{need:?} = {v}");
        }
        checked += 1;
    }
    assert!(checked >= 3, "only {checked} species checked");
}

/// A starving animal is told it is hungry, and a crash carries its reason.
#[test]
fn starving_animal_is_hungry() {
    let mut s = Sim::new(data(), 3, Start::Kelp);
    let tps = s.ticks_per_season();
    s.run(tps * 8);
    let urchin = s.species_index("purple_urchin").unwrap();
    let kelp = s.species_index("giant_kelp").unwrap();
    let lettuce = s.species_index("sea_lettuce").unwrap();
    // Put urchins everywhere kelp grows, then take all their food (kelp, sea lettuce, and
    // detritus) away.
    for c in 0..s.world.n_cells() {
        if s.world.pop(c, kelp) > 0.0 {
            *s.world.pop_mut(c, urchin) += 5.0;
        }
    }
    s.rules[urchin].state = SpeciesState::Established;
    let mut causes = Vec::new();
    for _ in 0..tps * 3 {
        for c in 0..s.world.n_cells() {
            *s.world.pop_mut(c, kelp) = 0.0;
            *s.world.pop_mut(c, lettuce) = 0.0;
            s.world.cells[c].detritus = 0.0;
        }
        s.step();
        for e in s.drain_events() {
            if let SimEvent::Collapsed { species, cause } = e
                && species == urchin
            {
                causes.push(cause);
            }
        }
    }
    let r = s.report(urchin).expect("urchins have a report");
    let food = r.needs.iter().find(|n| n.0 == Need::Food).unwrap().1;
    assert!(food < 0.1, "food meter {food}");
    if s.world.total(urchin) > 0.0 {
        assert_eq!(s.cause(urchin), Some(Cause::Hunger));
    }
    assert!(
        causes.iter().all(|c| *c == Some(Cause::Hunger)),
        "{causes:?}"
    );
}

#[test]
fn headcounts_read_sensibly() {
    let d = data::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/data")).unwrap();
    let by_id = |id: &str| d.species.iter().find(|s| s.id == id).unwrap();
    // Plants, plankton and microbes are not counted.
    for id in [
        "diatoms",
        "giant_kelp",
        "reef_coral",
        "sulfur_bacteria",
        "whalefall_bacteria",
    ] {
        assert!(!by_id(id).counted(), "{id} should show as coverage");
    }
    // Every animal is, with bigger animals fewer to a minimum population.
    for s in d.species.iter().filter(|s| s.role != Role::Producer) {
        assert!(s.counted(), "{} should be counted", s.id);
        assert!(
            s.mvp_headcount() >= 10.0,
            "{} mvp of {}",
            s.id,
            s.mvp_headcount()
        );
    }
    assert!(by_id("blue_whale").mvp_headcount() < by_id("orca").mvp_headcount());
    assert!(by_id("orca").mvp_headcount() < by_id("anchovy").mvp_headcount());
    assert!(by_id("anchovy").mvp_headcount() < by_id("copepods").mvp_headcount());
    // The minimum population in biomass is exactly the minimum headcount.
    let orca = by_id("orca");
    let n = orca.headcount(orca.mvp).unwrap();
    assert!((n - orca.mvp_headcount()).abs() < 1e-6);
}

#[test]
fn species_have_their_own_appetite() {
    let mut d = data();
    let picks: Vec<f64> = {
        let sim = Sim::new(d.clone(), 1, Start::Vents);
        (0..sim.data.species.len())
            .map(|s| sim.species_attraction(s))
            .collect()
    };
    assert!(picks.iter().all(|&p| (0.7..=1.4).contains(&p)));
    let distinct: std::collections::BTreeSet<u64> =
        picks.iter().map(|p| (p * 1000.0) as u64).collect();
    assert!(
        distinct.len() > picks.len() / 2,
        "appetites should differ between species"
    );
    // The species data can set it.
    d.species[0].attraction = Some(2.5);
    let sim = Sim::new(d, 1, Start::Vents);
    assert_eq!(sim.species_attraction(0), 2.5);
}

#[test]
fn arrivals_and_settling_are_spread_out() {
    let mut sim = Sim::new(data(), 7, Start::Vents);
    let mut ticks: Vec<(u64, bool)> = Vec::new();
    for _ in 0..sim.ticks_per_season() * 4 * 6 {
        sim.step();
        for e in sim.drain_events() {
            match e {
                SimEvent::Arrived { .. } => ticks.push((sim.tick, false)),
                SimEvent::Established { .. } => ticks.push((sim.tick, true)),
                _ => {}
            }
        }
    }
    assert!(ticks.len() >= 10, "species should arrive: {ticks:?}");
    let tps = sim.ticks_per_season();
    let off_edge = ticks.iter().filter(|(t, _)| t % tps != 0).count();
    assert!(
        off_edge * 2 > ticks.len(),
        "most should land mid-season: {ticks:?}"
    );
    let mut same = std::collections::BTreeMap::new();
    for t in &ticks {
        *same.entry(*t).or_insert(0) += 1;
    }
    let most = same.values().max().copied().unwrap_or(0);
    assert!(most <= 4, "{most} landed on one tick: {ticks:?}");
}

#[test]
fn stirring_cools_the_surface_in_a_heat_wave() {
    let mut s = Sim::new(data(), 3, Start::Reef);
    let home = s.home_col();
    let far = s.world.col_index(0, 0);
    s.heatwave = true;
    s.glory = 500.0;
    s.apply_now(Command {
        power: Power::StirCurrents,
        col: home,
    })
    .unwrap();
    let before = s.world.cells[World::cell_index(far, 0)].temperature;
    s.step();
    let stirred = s.world.cells[World::cell_index(home, 0)].temperature;
    let mut twin = Sim::new(data(), 3, Start::Reef);
    twin.heatwave = true;
    twin.step();
    let plain = twin.world.cells[World::cell_index(home, 0)].temperature;
    let lift = s.world.columns[home].stir_bonus;
    let cooled = plain - stirred;
    assert!(
        (cooled - s.data.events.upwelling_cooling * lift).abs() < 1e-6,
        "stir cooled {cooled} (far zone was {before})"
    );
}

#[test]
fn dead_zones_are_warned_and_stirring_clears_them() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    let col = s.home_col();
    // Next season holds a dead zone under the home bloom.
    s.forecast = Some(Weather {
        storms: vec![false; 1000],
        heatwave: false,
        dead_zone: Some(col),
    });
    let tps = s.ticks_per_season();
    while !(s.tick + 1).is_multiple_of(tps) {
        s.step();
    }
    s.drain_events();
    s.step();
    let ev = s.drain_events();
    assert!(
        ev.iter()
            .any(|e| matches!(e, SimEvent::DeadZone { col: c } if *c == col)),
        "dead zone formed"
    );
    assert!(s.world.columns[col].stale_ticks > 0);
    // Animals below the surface suffocate while it lasts.
    let fish = (0..s.data.species.len())
        .find(|&i| s.data.species[i].role != Role::Producer)
        .unwrap();
    let deep = World::cell_index(col, SEAFLOOR);
    *s.world.pop_mut(deep, fish) = 10.0;
    let mut calm = s.clone();
    calm.step();
    // The same sea without the dead zone, to see what it took.
    let mut fresh = s.clone();
    for c in &mut fresh.world.columns {
        c.stale_ticks = 0;
    }
    fresh.step();
    s.glory = 500.0;
    s.apply_now(Command {
        power: Power::StirCurrents,
        col,
    })
    .unwrap();
    s.step();
    assert_eq!(s.world.columns[col].stale_ticks, 0, "stirring cleared it");
    assert!(calm.world.columns[col].stale_ticks > 0);
    assert!(
        calm.world.pop(deep, fish) < fresh.world.pop(deep, fish),
        "the dead zone killed animals below the surface: {} vs {}, stale {} fish {}",
        calm.world.pop(deep, fish),
        fresh.world.pop(deep, fish),
        calm.world.columns[col].stale_ticks,
        calm.data.species[fish].id
    );
}

#[test]
fn the_forecast_warns_of_trouble_a_season_ahead() {
    let mut d = data();
    d.events.heatwave_chance = 1.0;
    let mut s = Sim::new(d, 3, Start::Reef);
    let mut warned = false;
    for _ in 0..4 * s.ticks_per_season() {
        s.step();
        for e in s.drain_events() {
            if matches!(e, SimEvent::HeatWaveComing) {
                warned = true;
                assert!(s.forecast.as_ref().is_some_and(|w| w.heatwave));
            }
        }
    }
    assert!(warned, "Triton warned of the summer heat wave");
}

#[test]
fn well_timed_powers_do_more() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    let col = s.home_col();
    s.glory = 900.0;
    // Wait for a spring tide, then stir: double the upwelling, and a combo.
    while !s.is_spring_tide() {
        s.step();
    }
    s.drain_events();
    s.apply_now(Command {
        power: Power::StirCurrents,
        col,
    })
    .unwrap();
    let ev = s.drain_events();
    assert!(ev.iter().any(|e| matches!(
        e,
        SimEvent::Combo {
            combo: Combo::TidalChurn,
            ..
        }
    )));
    let base = s.power_def(Power::StirCurrents).magnitude;
    assert!(
        (s.world.columns[col].stir_bonus - base * s.data.powers.combos.tidal_churn).abs() < 1e-9
    );

    // Seed into a storm: more iron than a calm seed.
    let mut calm = Sim::new(data(), 3, Start::OpenOcean);
    calm.glory = 900.0;
    let mut stormy = calm.clone();
    for (c, _) in stormy.world.within(col, 1) {
        stormy.world.columns[c].storm_ticks = 3;
    }
    let iron = |s: &Sim| s.world.cells[World::cell_index(col, 0)].iron;
    let (i0, j0) = (iron(&calm), iron(&stormy));
    for s in [&mut calm, &mut stormy] {
        s.apply_now(Command {
            power: Power::SeedWaters,
            col,
        })
        .unwrap();
    }
    assert!(iron(&stormy) - j0 > (iron(&calm) - i0) * 2.0);
    assert!(stormy.drain_events().iter().any(|e| matches!(
        e,
        SimEvent::Combo {
            combo: Combo::StormBloom,
            ..
        }
    )));
}

/// Open a vent with Earth-shake at `col`, whatever the cooldown and Glory.
fn shake(s: &mut Sim, col: usize) {
    s.glory = 1e6;
    s.cooldowns = vec![0; sim::Power::COUNT];
    s.apply_now(Command {
        power: Power::EarthShake,
        col,
    })
    .unwrap();
}

#[test]
fn settled_vent_life_reaches_a_far_new_vent() {
    let mut s = Sim::new(data(), 7, Start::Vents);
    let tps = s.ticks_per_season();
    s.run(tps * 8);
    let start = s.world.vents[0].col;
    let (sx, sy) = s.world.col_xy(start);
    // The deep column farthest from the starting vent.
    let far = (0..s.world.columns.len())
        .filter(|&c| s.world.columns[c].depth > 2000.0)
        .max_by_key(|&c| {
            let (x, y) = s.world.col_xy(c);
            x.abs_diff(sx).max(y.abs_diff(sy))
        })
        .unwrap();
    let (fx, fy) = s.world.col_xy(far);
    assert!(
        fx.abs_diff(sx).max(fy.abs_diff(sy)) >= 8,
        "map too small for the test"
    );
    shake(&mut s, far);
    let b = s.species_index("sulfur_bacteria").unwrap();
    let mut spread = false;
    for _ in 0..tps * 8 {
        s.step();
        spread |= s
            .drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::Spread { species, .. } if *species == b));
    }
    assert!(spread, "no Spread event for sulfur bacteria");
    let near: f64 = s
        .world
        .within(far, 1)
        .iter()
        .map(|&(c, _)| s.world.pop(World::cell_index(c, SEAFLOOR), b))
        .sum();
    assert!(near > 0.0, "sulfur bacteria never reached the new vent");
}

#[test]
fn heat_from_neighbouring_vents_does_not_stack() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    let w = s.world.width;
    let mid = s.world.ridge_column();
    // Vents on both sides of `mid`, none on it.
    shake(&mut s, mid - 1);
    shake(&mut s, mid + 1);
    s.step();
    let slot = s.world.deepest_water_slot(mid).unwrap();
    let base = s.data.world.band_temperature[slot];
    let t = s.world.cells[World::cell_index(mid, SEAFLOOR)].temperature;
    let one = s.data.world.vent_heat_neighbor;
    assert!(
        (t - base - one).abs() < 0.5,
        "zone between two vents is {t:.1} C, expected {:.1} C",
        base + one
    );
    assert!(mid % w >= 1);
}

#[test]
fn currents_carry_warm_water_north_and_cold_water_south() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    s.run(3 * 4 * s.ticks_per_season());
    let w = s.world.width;
    let row = s.world.height / 2;
    let surface = |x: usize| World::cell_index(row * w + x, 0);
    // The clockwise gyre runs north up the east edge and south down the west edge.
    assert!(s.heat_anomaly(surface(w - 1)) > 0.3, "east side warmer");
    assert!(s.heat_anomaly(surface(0)) < -0.3, "west side colder");
    let max = s.data.world.heat_max;
    assert!(s.flow.heat.iter().all(|h| h.abs() <= max + 1e-9));
    // The current field the game draws matches the sim's (half speed in twilight, none deeper).
    let col = row * w + w - 1;
    let (_, top) = s.current_at(col, 0);
    let (_, twilight) = s.current_at(col, 1);
    assert!(top < 0.0, "east edge flows north");
    assert!((twilight - top * 0.5).abs() < 1e-12);
    assert_eq!(s.current_at(col, 2), (0.0, 0.0));
}

#[test]
fn stirring_brings_up_cold_water() {
    let mut s = unlocked_sim(Start::OpenOcean);
    s.run(2 * s.ticks_per_season());
    // A deep zone in the middle of the map, away from the polar ice.
    let mid = s.world.height / 2 * s.world.width;
    let col = (mid..s.world.columns.len())
        .find(|&c| s.world.columns[c].depth > 2000.0)
        .unwrap();
    let cell = World::cell_index(col, 0);
    let before = s.heat_anomaly(cell);
    let up_before = s.vertical_flow(col);
    s.apply_now(Command {
        power: Power::StirCurrents,
        col,
    })
    .unwrap();
    s.run(13);
    assert!(s.vertical_flow(col) > up_before + 1.0, "water rises");
    let after = s.heat_anomaly(cell);
    assert!(after < before - 0.5, "surface cools: {before} -> {after}");
}

#[test]
fn heat_from_currents_survives_a_save() {
    let mut s = Sim::new(data(), 3, Start::OpenOcean);
    s.run(200);
    let back = Sim::load(&s.save(), data()).unwrap();
    assert_eq!(back.flow.heat, s.flow.heat);
    assert!(back.flow.heat.iter().any(|h| *h != 0.0));
}

#[test]
fn dead_zones_only_threaten_animals_below_a_bloom() {
    let mut d = data();
    d.events.dead_zone_chance = 1.0;
    let mut s = Sim::new(d, 3, Start::OpenOcean);
    let col = s.home_col();
    let cols = s.world.columns.len();
    // A huge bloom died at home last season, but nothing lives below it.
    s.local.bloom = [vec![0.0; cols], vec![0.0; cols]];
    s.local.bloom[1][col] = 1000.0;
    let n = s.data.species.len();
    for c in 0..s.world.n_cells() {
        if c % sim::SLOTS != 0 {
            for sp in 0..n {
                *s.world.pop_mut(c, sp) = 0.0;
            }
        }
    }
    let w = s.roll_weather_for_test(sim::Season::Summer);
    assert_eq!(w.dead_zone, None, "no warning over empty water");
    // Animals below it: now the bloom's rot is a threat worth a warning.
    let fish = (0..n)
        .find(|&i| s.data.species[i].role != Role::Producer)
        .unwrap();
    let below = (1..sim::SLOTS)
        .map(|k| World::cell_index(col, k))
        .find(|&c| s.world.cells[c].exists)
        .unwrap();
    *s.world.pop_mut(below, fish) = 50.0;
    let w = s.roll_weather_for_test(sim::Season::Summer);
    assert_eq!(w.dead_zone, Some(col));
}

/// Send a sardine group 10 zones east across the middle of the map, with `food` copepods in
/// every zone on the way, and return the share of the group that arrived.
fn sardine_trip(food: f64) -> f32 {
    let mut s = Sim::new(data(), 1, Start::OpenOcean);
    let sardine = s.species_index("sardine").unwrap();
    let n = s.world.n_species;
    let edible: Vec<usize> = ["copepods", "diatoms", "krill"]
        .iter()
        .map(|id| s.species_index(id).unwrap())
        .collect();
    let copepods = edible[0];
    let y = 12;
    let (from, to) = (s.world.col_index(6, y), s.world.col_index(16, y));
    for x in 6..=16 {
        let cell = world::World::cell_index(s.world.col_index(x, y), 0);
        for &e in &edible {
            s.world.pop[cell * n + e] = 0.0;
        }
        s.world.pop[cell * n + copepods] = food;
    }
    assert!(s.send_group(sardine, from, to, 10.0));
    let before = s.world.totals()[sardine];
    assert!(before >= 10.0, "the group counts in the species total");
    for _ in 0..40 {
        s.step();
        for ev in s.drain_events() {
            match ev {
                SimEvent::WanderArrived {
                    species, col, kept, ..
                } if species == sardine => {
                    assert_eq!(col, to);
                    return kept;
                }
                SimEvent::WanderLost { species, .. } if species == sardine => return 0.0,
                _ => {}
            }
        }
    }
    panic!("the group never arrived");
}

#[test]
fn groups_cross_good_water_but_starve_in_empty_water() {
    let empty = sardine_trip(0.0);
    let corridor = sardine_trip(50.0);
    assert!(
        empty < 0.7,
        "a group crossing empty water loses many: kept {empty}"
    );
    assert!(
        corridor > 0.85,
        "a group along a corridor keeps most: kept {corridor}"
    );
}

#[test]
fn groups_survive_saving_and_loading() {
    let mut s = Sim::new(data(), 1, Start::OpenOcean);
    let sardine = s.species_index("sardine").unwrap();
    let (from, to) = (s.world.col_index(6, 12), s.world.col_index(16, 12));
    assert!(s.send_group(sardine, from, to, 10.0));
    s.step();
    let loaded = Sim::load(&s.save(), data()).expect("loads");
    assert_eq!(loaded.world.journeys, s.world.journeys);
}
