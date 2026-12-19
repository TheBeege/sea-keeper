//! Developer hooks for rendering screenshots without a person at the keyboard.
//!
//! - `SEA_KEEPER_START=vents|seeps|ocean|kelp|reef|whalefall|polar` skips the menu and starts that branch;
//!   `tutorial` starts Triton's lesson (`SEA_KEEPER_LESSON=n` opens it at step n).
//! - `SEA_KEEPER_CODE=XXXX-XXXX-XXXX` (with `START`, which it overrides) starts that sea code as
//!   a challenge; `SEA_KEEPER_CODE=daily` starts today's daily sea.
//! - `SEA_KEEPER_SHOWCASE=1` fills every suitable zone with every species and pauses, to check art.
//! - `SEA_KEEPER_SEASONS=n` runs the sim n seasons before showing it (ignored with SHOWCASE).
//! - `SEA_KEEPER_UNLOCK_ALL=1` unlocks every power (`=n`: only the first n) and sets Glory to 900,
//!   to check the power bar. `SEA_KEEPER_AIM=i` aims power i (its index in `Power::ALL`).
//! - `SEA_KEEPER_CAM=x,y,z,yaw,pitch,distance` points the camera.
//! - `SEA_KEEPER_SHOT=a.png` saves a screenshot after a few seconds and quits. Several shots:
//!   `a.png@x,y,z,yaw,pitch,dist;b.png@...` moves the camera before each; `@+x,...` is
//!   relative to where the game first looked, with y
//!   measured up from the seafloor.
//! - `SEA_KEEPER_GALLERY=1` lines up every species on a sand patch at (400, -4, 0).
//! - `SEA_KEEPER_HIDE_UI=1` hides the HUD.
//! - `SEA_KEEPER_TRIUMPH=n` shows endgame n's win screen.
//! - `SEA_KEEPER_ACHIEVEMENTS=1` opens the achievements screen.
//! - `SEA_KEEPER_GAME_MENU=1` opens the in-game menu.
//! - `SEA_KEEPER_CODEX=1` opens the codex on the home branch; `pranks` on the Book of Pranks,
//!   or a branch name (`vents`, `ocean`, `kelp`, `seeps`, `reef`, `polar`, `whalefall`).
//! - `SEA_KEEPER_SETTINGS=<page>` opens the settings screen on that page.
//! - `SEA_KEEPER_WINDOW=WxH` opens the window at that size (any size, for phone layouts).
//! - `SEA_KEEPER_LAYOUT_CHECK=out` checks that the interface fits (`ui/layout_check.rs`).
//! - `SEA_KEEPER_CHALLENGE_OPEN=1` unfolds the challenge card's description (short screens).
//! - `SEA_KEEPER_STATS=1` opens the stats and history screen; `glory` shows the Glory graphs,
//!   `tierN` one tier's species, `trouble` filters the timeline to trouble.
//! - `SEA_KEEPER_WANDER=id,dx,dy,ticks[,corridor]` sends a group of that species from the start
//!   zone toward (dx, dy) and runs `ticks` ticks; `corridor` feeds the first half of the way.
//! - `SEA_KEEPER_PICK=id` picks that species and opens it in the drawer.
//! - `SEA_KEEPER_FOCUS_SPECIES=id` starts the camera on the zone where that species is most common.
//! - `SEA_KEEPER_OVERLAY=nitrate|iron|silica|sulfide|temperature|light|fit|currents|updown|flow3d`
//!   shows that map layer.
//! - `SEA_KEEPER_SLICE=n` hides the n shallowest bands (0 to 3).
//! - `SEA_KEEPER_PHOTO=filter,blur,clarity,fov,tilt[,nopanel];...` takes each shot in photo
//!   mode with that look (one entry per shot, the last repeats; `-` for none), e.g.
//!   `abyss,strong,5,45,0`.
//! - `SEA_KEEPER_PRANK=id` settles that prank's creature where the camera looks and brings its
//!   god down over it, so the creature is scheming. `SEA_KEEPER_PRANK_OK=s` gives the okay
//!   after s seconds, to catch Poseidon's "psst" and the punchline.
//! - `SEA_KEEPER_MEDDLE=god:ticks` has that god plot a meddle on the zone the camera looks at,
//!   landing after `ticks` ticks (default 13). `SEA_KEEPER_GRUDGE=god:share,...` sets grudges.

use crate::AppState;
use crate::camera::OrbitCam;
use crate::sim_plugin::{NewGame, SimRes, SimWorker, Speed};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use sim::Start;

pub struct DevShotPlugin;

#[derive(Resource)]
struct ShotTimer(f32, usize);

/// Where the camera looked when the game started (shots starting with `+` are relative to it).
#[derive(Resource, Default)]
struct StartFocus(Vec3);

impl Plugin for DevShotPlugin {
    fn build(&self, app: &mut App) {
        let Ok(start) = crate::appenv::var("START") else {
            return;
        };
        let req = if start == "tutorial" {
            NewGame::Tutorial
        } else {
            NewGame::Fresh {
                start: start_named(&start),
                name: None,
                code: None,
                challenge: None,
            }
        };
        let req = match crate::appenv::var("CODE").ok() {
            Some(c) => {
                let day = crate::challenge::today();
                let (code, daily) = if c == "daily" {
                    (sim::challenge::SeaCode::daily(day), Some(day))
                } else {
                    (
                        sim::challenge::SeaCode::decode(&c).expect("SEA_KEEPER_CODE"),
                        None,
                    )
                };
                NewGame::Fresh {
                    start: code.start,
                    name: None,
                    code: Some(code),
                    challenge: Some(crate::saves::ChallengeMeta { daily, score: None }),
                }
            }
            None => req,
        };
        app.insert_resource(req)
            .insert_resource(ShotTimer(0.0, 0))
            .init_resource::<StartFocus>()
            .add_systems(
                OnEnter(AppState::Playing),
                (prepare.after(crate::camera::focus_start), dev_input),
            )
            .add_systems(
                Update,
                (shoot, hide_ui, okay_prank).run_if(in_state(AppState::Playing)),
            );
    }
}

fn start_named(name: &str) -> Start {
    match name {
        "seeps" => Start::Seeps,
        "ocean" => Start::OpenOcean,
        "kelp" => Start::Kelp,
        "reef" => Start::Reef,
        "whalefall" => Start::WhaleFall,
        "polar" => Start::Polar,
        _ => Start::Vents,
    }
}

/// `SETTINGS=controls` or `controls-pad` opens the Controls page (keys or controller), and
/// `PAD_CURSOR=x,y` shows the controller's cursor there, for screenshots.
fn dev_input(
    mut screen: ResMut<crate::settings::SettingsScreen>,
    mut pad: ResMut<crate::gamepad::PadState>,
) {
    if let Ok(page) = crate::appenv::var("SETTINGS")
        && page.starts_with("controls")
    {
        screen.open = true;
        screen.tab = crate::settings::Tab::Controls;
        screen.pad_view = page == "controls-pad";
    }
    if let Some((x, y)) = crate::appenv::var("PAD_CURSOR")
        .ok()
        .and_then(|v| v.split_once(',').map(|(a, b)| (a.parse(), b.parse())))
        .and_then(|(a, b)| Some((a.ok()?, b.ok()?)))
    {
        pad.active = true;
        pad.cursor = Vec2::new(x, y);
    }
}

#[allow(clippy::too_many_arguments)]
fn prepare(
    mut sim: ResMut<SimRes>,
    mut speed: ResMut<Speed>,
    mut cam: ResMut<OrbitCam>,
    mut start: ResMut<StartFocus>,
    mut worker: ResMut<SimWorker>,
    mut party: ResMut<crate::profile::Celebration>,
    mut ach_open: ResMut<crate::ui::achievements::AchievementsOpen>,
    mut overlay: ResMut<crate::view::Overlay>,
    mut slice: ResMut<crate::view::DepthSlice>,
    mut stats: ResMut<crate::ui::stats::StatsUi>,
    mut gazette: ResMut<crate::ui::gazette::GazetteUi>,
    mut settings_screen: ResMut<crate::settings::SettingsScreen>,
    mut captions: ResMut<crate::access::Captions>,
    mut targeting: ResMut<crate::ui::Targeting>,
    (mut selection, mut ui, mut game_menu): (
        ResMut<crate::view::Selection>,
        ResMut<crate::ui::UiState>,
        ResMut<crate::ui::GameMenu>,
    ),
) {
    if crate::appenv::var("GAME_MENU").is_ok() {
        game_menu.open = true;
    }
    if crate::appenv::var("CHALLENGE_OPEN").is_ok() {
        ui.challenge_open = true;
    }
    if let Ok(tab) = crate::appenv::var("CODEX") {
        use sim::Branch;
        ui.codex_open = true;
        match tab.as_str() {
            "pranks" => ui.codex_pranks = true,
            "vents" => ui.codex_branch = Branch::Vents,
            "ocean" => ui.codex_branch = Branch::OpenOcean,
            "kelp" => ui.codex_branch = Branch::Kelp,
            "seeps" => ui.codex_branch = Branch::Seeps,
            "reef" => ui.codex_branch = Branch::Reef,
            "polar" => ui.codex_branch = Branch::Polar,
            "whalefall" => ui.codex_branch = Branch::WhaleFall,
            _ => {}
        }
    }
    // `SETTINGS=general`, `audio`, `display`, `graphics`, `moments`, `access`, `privacy` or
    // `mods` opens the settings screen on that page.
    if let Ok(tab) = crate::appenv::var("SETTINGS") {
        settings_screen.open = true;
        if let Some(t) = crate::settings::Tab::named(&tab) {
            settings_screen.tab = t;
        }
    }
    // `CAPTIONS=1` shows a few captions (when captions are on), for a screenshot.
    if crate::appenv::var_os("CAPTIONS").is_some() {
        for id in [
            "caption-call-humpback",
            "caption-life-crackle",
            "caption-settled",
        ] {
            captions.push(id);
        }
    }
    if let Ok(name) = crate::appenv::var("OVERLAY") {
        use crate::view::Overlay;
        *overlay = match name.as_str() {
            "nitrate" => Overlay::Nitrate,
            "iron" => Overlay::Iron,
            "silica" => Overlay::Silica,
            "sulfide" => Overlay::Sulfide,
            "temperature" => Overlay::Temperature,
            "light" => Overlay::Light,
            "fit" => Overlay::Fit,
            "currents" => Overlay::Currents,
            "updown" => Overlay::UpDown,
            "flow3d" => Overlay::Flow3d,
            _ => Overlay::None,
        };
    }
    if let Some(n) = crate::appenv::var("SLICE")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        slice.0 = n.min(3);
    }
    if let Ok(v) = crate::appenv::var("STATS") {
        use crate::ui::stats::{StatsView, TimelineFilter};
        stats.open = true;
        if v == "glory" {
            stats.view = StatsView::Glory;
        }
        if let Some(n) = v.strip_prefix("tier").and_then(|n| n.parse::<u8>().ok()) {
            stats.tier = Some(n);
        }
        if v == "trouble" {
            stats.filter = Some(TimelineFilter::Trouble);
        }
    }
    // `GAZETTE=1` opens the newest Olympus Gazette (`GAZETTE=<year>` an older one);
    // `GAZETTE=notice` shows the "Extra!" card instead. Pair it with `SEASONS`.
    if let Ok(v) = crate::appenv::var("GAZETTE") {
        if v == "notice" {
            gazette.notice = Some((
                ((crate::appenv::var("SEASONS")
                    .ok()
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or(4))
                    / 4)
                .max(1),
                0.0,
            ));
        } else {
            gazette.open = true;
            gazette.year = v.parse::<u32>().ok().filter(|&y| y > 1);
        }
    }
    if crate::appenv::var("ACHIEVEMENTS").is_ok() {
        ach_open.0 = true;
    }
    if let Some(n) = crate::appenv::var("TRIUMPH")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        party.0 = Some(n);
    }
    // The sim is edited below, so the worker must take the new state.
    worker.reset();
    start.0 = cam.focus;
    let s = &mut sim.0;
    // The zone the game flies to at the start, before any seasons pass.
    let home = crate::camera::start_col(s);
    if crate::appenv::var_os("SHOWCASE").is_some() {
        for a in s.world.seep_active.iter_mut() {
            *a = true;
        }
        s.step();
        let n = s.world.n_species;
        for cell in 0..s.world.n_cells() {
            if !s.world.cells[cell].exists {
                continue;
            }
            for sp in 0..n {
                if s.suitable(cell, sp) {
                    *s.world.pop_mut(cell, sp) = 2.0 + (cell * 7 + sp * 13) as f64 % 5.0;
                }
            }
        }
        speed.set(0.0);
    } else if let Some(n) = crate::appenv::var("SEASONS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        let ticks = n * s.ticks_per_season();
        if crate::appenv::var_os("GAZETTE").is_some() {
            // Say yes to every prank on the way, so the paper has gossip to print.
            for _ in 0..ticks {
                s.step();
                s.approve_prank();
            }
        } else {
            s.run(ticks);
        }
        let _ = s.drain_events();
    }
    if let Ok(v) = crate::appenv::var("UNLOCK_ALL") {
        let n = v.parse::<usize>().unwrap_or(usize::MAX);
        for (i, u) in s.unlocked.iter_mut().enumerate() {
            *u = i < n;
        }
        s.glory = 900.0;
    }
    // `SEA_KEEPER_CAST=i,dx,dy;...`: use power i at the zone the game starts on, shifted by
    // (dx, dy), then
    // run `SEA_KEEPER_CAST_TICKS` ticks so the area shows what it changed.
    if let Ok(v) = crate::appenv::var("CAST") {
        let (hx, hy) = s.world.col_xy(home);
        for item in v.split(';') {
            let f: Vec<i64> = item
                .split(',')
                .filter_map(|x| x.trim().parse().ok())
                .collect();
            let Some(&power) = f.first().and_then(|&i| sim::Power::ALL.get(i as usize)) else {
                continue;
            };
            let (dx, dy) = (
                f.get(1).copied().unwrap_or(0),
                f.get(2).copied().unwrap_or(0),
            );
            let x = (hx as i64 + dx).clamp(0, s.world.width as i64 - 1) as usize;
            let y = (hy as i64 + dy).clamp(0, s.world.height as i64 - 1) as usize;
            s.glory = s.glory.max(900.0);
            let col = s.world.col_index(x, y);
            if let Err(e) = s.apply_now(sim::Command { power, col }) {
                warn!("devshot cast {power:?}: {e:?}");
            }
        }
        if let Some(n) = crate::appenv::var("CAST_TICKS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
        {
            s.run(n);
        }
        let _ = s.drain_events();
    }
    // `SEA_KEEPER_DEAD_ZONE=dx,dy`: forecast a dead zone there; `SEA_KEEPER_STALE=dx,dy`: one
    // already formed there (both relative to the start zone).
    let (hx, hy) = s.world.col_xy(home);
    let near = |s: &sim::Sim, v: &str| {
        let f: Vec<i64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let x = (hx as i64 + f.first().copied().unwrap_or(0)).clamp(0, s.world.width as i64 - 1);
        let y = (hy as i64 + f.get(1).copied().unwrap_or(0)).clamp(0, s.world.height as i64 - 1);
        s.world.col_index(x as usize, y as usize)
    };
    // `SEA_KEEPER_WANDER=id,dx,dy,ticks`: send a group of that species from the start zone to
    // the zone (dx, dy) away, then run `ticks` ticks so it is on its way.
    if let Ok(v) = crate::appenv::var("WANDER") {
        let f: Vec<&str> = v.split(',').map(str::trim).collect();
        if let Some(sp) = f.first().and_then(|id| s.species_index(id)) {
            let num = |i: usize| f.get(i).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
            let to = near(s, &format!("{},{}", num(1), num(2)));
            let biomass = s.data.species[sp].founder_biomass;
            if !s.send_group(sp, home, to, biomass) {
                warn!("devshot wander: {} can't live at the start zone", f[0]);
            }
            // `corridor` as a fifth value: fill the first half of the way with its first food.
            if f.get(4) == Some(&"corridor")
                && let Some(j) = s.world.journeys.last().cloned()
                && let Some(food) = s.data.species[sp]
                    .diet
                    .first()
                    .and_then(|d| s.species_index(&d.food))
            {
                let route = s.route_ahead(&j);
                for &(c, _) in route.iter().take(route.len() / 2 + 1) {
                    *s.world
                        .pop_mut(sim::world::World::cell_index(c, j.slot), food) = 60.0;
                }
            }
            s.run(num(3).max(0) as u64);
            let _ = s.drain_events();
        }
    }
    if let Ok(v) = crate::appenv::var("DEAD_ZONE") {
        let col = near(s, &v);
        let mut f = s.forecast.clone().unwrap_or_default();
        f.dead_zone = Some(col);
        s.forecast = Some(f);
    }
    if let Ok(v) = crate::appenv::var("STALE") {
        let col = near(s, &v);
        for (c, _) in s.world.within(col, 1) {
            s.world.columns[c].stale_ticks = 13;
        }
    }
    if let Some(i) = crate::appenv::var("AIM")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        targeting.0 = sim::Power::ALL.get(i).copied();
    }
    if let Some(m) = crate::appenv::var("SPEED")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        speed.set(m);
    }
    // Look at the zone where a species is most plentiful.
    if let Ok(id) = crate::appenv::var("FOCUS_SPECIES")
        && let Some(sp) = s.species_index(&id)
    {
        let w = &s.world;
        let best = (0..w.columns.len()).max_by(|&a, &b| {
            let pa: f64 = (0..sim::SLOTS)
                .map(|sl| w.pop(sim::World::cell_index(a, sl), sp))
                .sum();
            let pb: f64 = (0..sim::SLOTS)
                .map(|sl| w.pop(sim::World::cell_index(b, sl), sp))
                .sum();
            pa.total_cmp(&pb)
        });
        if let Some(col) = best {
            let c = crate::view::col_center(w, col);
            start.0 = c;
            cam.focus = c + Vec3::Y * crate::view::depth_to_y(w.columns[col].depth) * 0.5;
        }
    }
    // `PICK=id` picks that species and opens it in the drawer.
    if let Ok(id) = crate::appenv::var("PICK")
        && let Some(sp) = s.species_index(&id)
    {
        selection.species = Some(sp);
        ui.drawer_open = true;
        ui.drawer_tab = crate::ui::DrawerTab::Species;
    }
    if let Ok(id) = crate::appenv::var("PRANK")
        && let Some(p) = s.data.gods.pranks.iter().position(|p| p.id == id)
    {
        let def = s.data.gods.pranks[p].clone();
        let (x, z) = (
            (cam.focus.x / crate::view::COL + s.world.width as f32 / 2.0) as usize,
            (cam.focus.z / crate::view::COL + s.world.height as f32 / 2.0) as usize,
        );
        let col = s
            .world
            .col_index(x.min(s.world.width - 1), z.min(s.world.height - 1));
        if let (Some(sp), Some(god)) = (s.species_index(&def.species), s.god_index(&def.god)) {
            s.rules[sp].state = sim::SpeciesState::Established;
            let slot = (0..sim::SLOTS)
                .find(|&sl| s.world.cells[sim::World::cell_index(col, sl)].exists)
                .unwrap_or(0);
            let cell = sim::World::cell_index(col, slot);
            *s.world.pop_mut(cell, sp) += 5.0;
            s.stage_visit(god, col);
        }
        speed.set(0.0);
    }
    let focus_col = |s: &sim::Sim| {
        let (x, z) = (
            (cam.focus.x / crate::view::COL + s.world.width as f32 / 2.0) as usize,
            (cam.focus.z / crate::view::COL + s.world.height as f32 / 2.0) as usize,
        );
        s.world
            .col_index(x.min(s.world.width - 1), z.min(s.world.height - 1))
    };
    if let Ok(v) = crate::appenv::var("GRUDGE") {
        for part in v.split(',') {
            if let Some((id, k)) = part.split_once(':')
                && let (Some(g), Ok(k)) = (s.god_index(id), k.parse::<f64>())
            {
                s.olympus.grudges.resize(s.data.gods.gods.len(), 0.0);
                s.olympus.grudges[g] = k * s.data.gods.grudge_max;
            }
        }
    }
    if let Ok(v) = crate::appenv::var("MEDDLE") {
        let (id, ticks) = v.split_once(':').unwrap_or((v.as_str(), "13"));
        if let Some(g) = s.god_index(id) {
            let col = focus_col(s);
            s.stage_meddle(g, col, ticks.parse().unwrap_or(13));
        }
    }
    if let Ok(v) = crate::appenv::var("CAM") {
        let f: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if f.len() == 6 {
            cam.focus = Vec3::new(f[0], f[1], f[2]);
            cam.yaw = f[3];
            cam.pitch = f[4];
            cam.distance = f[5];
            cam.target = None;
        }
    }
}

/// `SEA_KEEPER_PRANK_OK=s`: press the scheming creature's okay after s seconds.
fn okay_prank(
    mut commands: Commands,
    time: Res<Time>,
    mut done: Local<bool>,
    buttons: Query<Entity, With<crate::gods::OkayButton>>,
) {
    let Some(after) = crate::appenv::var("PRANK_OK")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    else {
        return;
    };
    if *done || time.elapsed_secs() < after {
        return;
    }
    if let Some(e) = buttons.iter().next() {
        commands.trigger(bevy::ui_widgets::Activate { entity: e });
        *done = true;
    }
}

/// Camera for one shot: whether it is relative to the start, and x,y,z,yaw,pitch,distance.
type ShotView = (bool, Vec<f32>);

/// One screenshot: where to save it and, optionally, where to point the camera first.
fn shot_list() -> Vec<(String, Option<ShotView>)> {
    let Ok(v) = crate::appenv::var("SHOT") else {
        return Vec::new();
    };
    // `a.png` or `a.png@x,y,z,yaw,pitch,dist;b.png@...`
    v.split(';')
        .filter(|s| !s.is_empty())
        .map(|item| match item.split_once('@') {
            Some((path, cam)) => (
                path.to_string(),
                Some((
                    cam.starts_with('+'),
                    cam.trim_start_matches('+')
                        .split(',')
                        .filter_map(|x| x.trim().parse().ok())
                        .collect(),
                )),
            ),
            None => (item.to_string(), None),
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<ShotTimer>,
    mut cam: ResMut<OrbitCam>,
    start: Res<StartFocus>,
    sim: Res<SimRes>,
    mut exit: MessageWriter<AppExit>,
    mut photo: ResMut<crate::photo::PhotoMode>,
    mut photo_frames: Local<u32>,
    mut photo_exit_at: Local<Option<f32>>,
) {
    let shots = shot_list();
    if shots.is_empty() {
        return;
    }
    timer.0 += time.delta_secs();
    let wait: f32 = crate::appenv::var("SHOT_WAIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4.0);
    let gap = 2.5;
    let index = timer.1;
    if index >= shots.len() {
        if timer.0 > wait + gap * shots.len() as f32 + 3.0 {
            exit.write(AppExit::Success);
        }
        return;
    }
    // Leave photo mode a moment after its shot (the capture happens on a later frame).
    if let Some(at) = *photo_exit_at
        && timer.0 > at
    {
        photo.want_exit = true;
        *photo_exit_at = None;
    }
    let (path, view) = &shots[index];
    let due = wait + gap * index as f32;
    // Point the camera a moment before the shot so the frame settles.
    if let Some((relative, f)) = view
        && f.len() == 6
        && timer.0 > due - gap * 0.8
    {
        cam.focus = if *relative {
            // x and z from where the game first looked, y above the seafloor there.
            let (x, z) = (start.0.x + f[0], start.0.z + f[2]);
            Vec3::new(
                x,
                crate::art::terrain::height_at(&sim.0.world, x, z) + f[1],
                z,
            )
        } else {
            Vec3::new(f[0], f[1], f[2])
        };
        cam.yaw = f[3];
        cam.pitch = f[4];
        cam.distance = f[5];
        cam.target = None;
    }
    // `-` takes that shot outside photo mode.
    let photo_look = crate::appenv::var("PHOTO").ok().and_then(|v| {
        let looks: Vec<&str> = v.split(';').collect();
        let look = looks[index.min(looks.len() - 1)];
        (look != "-").then(|| crate::photo::parse_look(look))
    });
    if let Some((look, panel)) = photo_look
        && timer.0 > due - gap * 0.4
        && !photo.on
        && photo_exit_at.is_none()
    {
        photo.on = true;
        photo.look = look;
        photo.set_panel_hidden(!panel);
        *photo_frames = 0;
    }
    // Give photo mode a few frames to take over the camera and hide the interface.
    *photo_frames += 1;
    if timer.0 > due && (photo_look.is_none() || (photo.on && *photo_frames > 6)) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
        timer.1 += 1;
        if photo.on {
            *photo_exit_at = Some(timer.0 + 0.5);
        }
    }
}

/// `SEA_KEEPER_HIDE_UI=1` hides the HUD for clean shots.
fn hide_ui(mut q: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>) {
    if crate::appenv::var_os("HIDE_UI").is_none() {
        return;
    }
    for mut v in &mut q {
        *v = Visibility::Hidden;
    }
}

/// `SEA_KEEPER_BENCH=n`: after 30 warm-up frames, time n frames of main-world CPU work, count
/// what is drawn, print one `BENCH` line and quit. `SEA_KEEPER_SPEED=m` sets the game speed.
pub struct BenchPlugin;

#[derive(Resource, Default)]
struct Bench {
    frame: u32,
    start: Option<std::time::Instant>,
    samples: Vec<f64>,
    walls: Vec<f64>,
    last_wall: Option<std::time::Instant>,
}

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        if crate::appenv::var_os("BENCH").is_none() {
            return;
        }
        app.init_resource::<Bench>()
            .add_systems(First, bench_begin)
            .add_systems(Last, bench_end.run_if(in_state(AppState::Playing)));
    }
}

fn bench_begin(mut b: ResMut<Bench>) {
    let now = std::time::Instant::now();
    b.start = Some(now);
}

fn bench_end(
    mut b: ResMut<Bench>,
    meshes: Res<Assets<Mesh>>,
    all: Query<Entity>,
    critters: Query<&Mesh3d, With<crate::view::Critter>>,
    drawn: Query<(&Mesh3d, &ViewVisibility)>,
    mut exit: MessageWriter<AppExit>,
    sim: Res<SimRes>,
) {
    let now = std::time::Instant::now();
    let warm = 30;
    let frames: u32 = crate::appenv::var("BENCH")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(120);
    b.frame += 1;
    if b.frame > warm {
        let cpu = (now - b.start.unwrap()).as_secs_f64() * 1000.0;
        b.samples.push(cpu);
        if let Some(l) = b.last_wall {
            b.walls.push((now - l).as_secs_f64() * 1000.0);
        }
    }
    b.last_wall = Some(now);
    if b.frame < warm + frames {
        return;
    }
    let tris = |m: &Mesh3d| {
        meshes
            .get(&m.0)
            .map(|m| m.indices().map(|i| i.len()).unwrap_or(m.count_vertices()) / 3)
            .unwrap_or(0)
    };
    let crit_tris: usize = critters.iter().map(tris).sum();
    let (mut vis_n, mut vis_tris, mut all_tris) = (0, 0, 0);
    for (m, v) in &drawn {
        let t = tris(m);
        all_tris += t;
        if v.get() {
            vis_n += 1;
            vis_tris += t;
        }
    }
    let mut s = b.samples.clone();
    s.sort_by(f64::total_cmp);
    let mut w = b.walls.clone();
    w.sort_by(f64::total_cmp);
    let mean = s.iter().sum::<f64>() / s.len() as f64;
    let wm = w.iter().sum::<f64>() / w.len().max(1) as f64;
    println!(
        "BENCH map {}x{} tick={} entities={} critters={} critter_tris={} mesh_entities={} all_tris={} visible={} visible_tris={} main_cpu_ms mean={:.2} p95={:.2} wall_ms mean={:.2}",
        sim.0.world.width,
        sim.0.world.height,
        sim.0.tick,
        all.iter().count(),
        critters.iter().count(),
        crit_tris,
        drawn.iter().count(),
        all_tris,
        vis_n,
        vis_tris,
        mean,
        s[s.len() * 95 / 100],
        wm
    );
    exit.write(AppExit::Success);
}
