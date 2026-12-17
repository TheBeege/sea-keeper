//! DIAG (do not merge): indirect drawing alternates ON/OFF on each launch (Bevy
//! crashes if it changes at runtime); HDR alternates ON/OFF every five seconds.
use bevy::camera::Hdr;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::NoIndirectDrawing;

use crate::camera::MainCamera;

pub struct DiagPlugin;

#[derive(Component)]
struct DiagLabel;

#[derive(Resource)]
struct IndirectOff(bool);

impl Plugin for DiagPlugin {
    fn build(&self, app: &mut App) {
        // Flip a marker file each launch.
        let f = crate::sim_plugin::save_dir().join("diag_indirect_off");
        let off = f.exists();
        if off {
            let _ = std::fs::remove_file(&f);
        } else {
            let _ = std::fs::create_dir_all(crate::sim_plugin::save_dir());
            let _ = std::fs::write(&f, b"1");
        }
        app.insert_resource(IndirectOff(off))
            .add_systems(Startup, spawn_label)
            .add_systems(Update, cycle);
    }
}

fn spawn_label(mut commands: Commands) {
    commands.spawn((
        DiagLabel,
        Text::new("DIAG"),
        TextFont {
            font_size: bevy::text::FontSize::Px(22.0),
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 0.0)),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        GlobalZIndex(1000),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(62.0),
            left: Val::Percent(5.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        },
    ));
}

fn cycle(
    time: Res<Time<Real>>,
    off: Res<IndirectOff>,
    mut last: Local<Option<u32>>,
    mut commands: Commands,
    cams: Query<Entity, With<MainCamera>>,
    added: Query<Entity, Added<MainCamera>>,
    mut label: Query<&mut Text, With<DiagLabel>>,
) {
    let hdr = ((time.elapsed_secs() / 5.0) as u32).is_multiple_of(2);
    let indirect = !off.0;
    let state = u32::from(!indirect) * 2 + u32::from(!hdr);
    if !indirect {
        for cam in &added {
            commands.entity(cam).insert(NoIndirectDrawing);
        }
    }
    if cams.is_empty() || *last == Some(state) {
        return;
    }
    *last = Some(state);
    for cam in &cams {
        let mut e = commands.entity(cam);
        if hdr {
            e.insert((Hdr, crate::camera::bloom()));
        } else {
            e.remove::<(Hdr, Bloom)>();
        }
    }
    for mut t in &mut label {
        t.0 = format!(
            "{}  indirect {}  hdr {}  (relaunch flips indirect)",
            ["S1", "S2", "S3", "S4"][state as usize],
            if indirect { "ON" } else { "OFF" },
            if hdr { "ON" } else { "OFF" }
        );
    }
}
