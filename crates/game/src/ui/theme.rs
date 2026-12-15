//! The look: colours, panels, chips, icons and button styles shared by every screen.

use crate::i18n::font;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

/// Glassy navy panel.
pub const PANEL: Color = Color::srgba(0.031, 0.078, 0.141, 0.88);
/// A deeper panel for menus and pop-ups.
pub const PANEL_SOLID: Color = Color::srgba(0.031, 0.078, 0.141, 0.95);
/// Faint card inside a panel.
pub const CARD: Color = Color::srgba(0.55, 0.78, 1.0, 0.05);
pub const CARD_DEEP: Color = Color::srgba(0.031, 0.078, 0.141, 0.82);
/// Hairline borders.
pub const LINE: Color = Color::srgba(0.55, 0.78, 1.0, 0.16);
pub const LINE_STRONG: Color = Color::srgba(0.55, 0.78, 1.0, 0.4);

pub const INK: Color = Color::srgb(0.91, 0.945, 0.984);
pub const BODY: Color = Color::srgb(0.718, 0.784, 0.863);
pub const QUIET: Color = Color::srgb(0.561, 0.651, 0.749);

pub const TEAL: Color = Color::srgb(0.31, 0.82, 0.773);
pub const TEAL_SOFT: Color = Color::srgb(0.624, 0.89, 0.855);
pub const GOLD: Color = Color::srgb(0.949, 0.757, 0.306);
pub const GOLD_SOFT: Color = Color::srgb(0.969, 0.843, 0.494);
pub const GREEN: Color = Color::srgb(0.435, 0.816, 0.549);
pub const ORANGE: Color = Color::srgb(0.949, 0.62, 0.298);
pub const BLUE: Color = Color::srgb(0.486, 0.718, 1.0);
pub const VIOLET: Color = Color::srgb(0.78, 0.651, 1.0);
pub const PINK: Color = Color::srgb(1.0, 0.561, 0.639);
pub const RED: Color = Color::srgb(1.0, 0.478, 0.541);
pub const SAND: Color = Color::srgb(0.851, 0.78, 0.627);
pub const SUN: Color = Color::srgb(1.0, 0.827, 0.42);
/// Whale fall: old bone.
pub const BONE: Color = Color::srgb(0.902, 0.871, 0.78);
/// Polar seas: pale sea ice.
pub const ICE: Color = Color::srgb(0.698, 0.902, 1.0);

/// Ink that reads on a teal or gold button.
pub const ON_ACCENT: Color = Color::srgb(0.024, 0.133, 0.165);

/// A colour at another alpha.
pub fn alpha(c: Color, a: f32) -> Color {
    c.with_alpha(a)
}

/// The bundled line icons (white, tinted when drawn). See `tools/gen_icons.py`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Bolt,
    Helm,
    Crescent,
    Wheat,
    Hammer,
    Seal,
    Owl,
    WingedHelm,
    Shell,
    Lyre,
    Trident,
    Vents,
    Ocean,
    Kelp,
    Seeps,
    Reef,
    WhaleFall,
    Polar,
    Laurel,
    Glory,
    Spring,
    Summer,
    Autumn,
    Winter,
    Fish,
    SeaBunny,
    Pause,
    Play,
    Layers,
    Cutaway,
    Codex,
    Gear,
    EyeOff,
    Globe,
    Close,
    ChevronRight,
    ChevronLeft,
    ChevronDown,
    #[allow(dead_code)]
    Arrow,
    Pin,
    Conch,
    Warn,
    Check,
    EarthShake,
    Stir,
    Seed,
    Raise,
    Halcyon,
    Aeolus,
    Shelf,
    Wait,
    Producer,
    Chemo,
    Grazer,
    Predator,
    Symbiont,
    Scavenger,
    Thermo,
    Menu,
    Save,
    Trash,
    Plus,
    Edit,
    Folder,
    Exit,
    Camera,
    Chart,
    News,
}

impl Icon {
    pub fn path(self) -> &'static str {
        use Icon::*;
        match self {
            Bolt => "icons/bolt.png",
            Helm => "icons/helm.png",
            Crescent => "icons/crescent.png",
            Wheat => "icons/wheat.png",
            Hammer => "icons/hammer.png",
            Seal => "icons/seal.png",
            Owl => "icons/owl.png",
            WingedHelm => "icons/winged-helm.png",
            Shell => "icons/shell.png",
            Lyre => "icons/lyre.png",
            Trident => "icons/trident.png",
            Vents => "icons/vents.png",
            Ocean => "icons/ocean.png",
            Kelp => "icons/kelp.png",
            Seeps => "icons/seeps.png",
            Reef => "icons/reef.png",
            WhaleFall => "icons/whalefall.png",
            Polar => "icons/polar.png",
            Laurel => "icons/laurel.png",
            Glory => "icons/glory.png",
            Spring => "icons/spring.png",
            Summer => "icons/summer.png",
            Autumn => "icons/autumn.png",
            Winter => "icons/winter.png",
            Fish => "icons/fish.png",
            SeaBunny => "icons/sea-bunny.png",
            Pause => "icons/pause.png",
            Play => "icons/play.png",
            Layers => "icons/layers.png",
            Cutaway => "icons/cutaway.png",
            Codex => "icons/codex.png",
            Gear => "icons/gear.png",
            EyeOff => "icons/eye-off.png",
            Globe => "icons/globe.png",
            Close => "icons/close.png",
            ChevronRight => "icons/chevron-right.png",
            ChevronLeft => "icons/chevron-left.png",
            ChevronDown => "icons/chevron-down.png",
            Arrow => "icons/arrow.png",
            Pin => "icons/pin.png",
            Conch => "icons/conch.png",
            Warn => "icons/warn.png",
            Check => "icons/check.png",
            EarthShake => "icons/earth-shake.png",
            Stir => "icons/stir.png",
            Seed => "icons/seed.png",
            Raise => "icons/raise.png",
            Halcyon => "icons/halcyon.png",
            Aeolus => "icons/aeolus.png",
            Shelf => "icons/shelf.png",
            Wait => "icons/wait.png",
            Producer => "icons/producer.png",
            Chemo => "icons/chemo.png",
            Grazer => "icons/grazer.png",
            Predator => "icons/predator.png",
            Symbiont => "icons/symbiont.png",
            Scavenger => "icons/scavenger.png",
            Thermo => "icons/thermo.png",
            Menu => "icons/menu.png",
            Save => "icons/save.png",
            Trash => "icons/trash.png",
            Plus => "icons/plus.png",
            Edit => "icons/edit.png",
            Folder => "icons/folder.png",
            Exit => "icons/exit.png",
            Camera => "icons/camera.png",
            Chart => "icons/chart.png",
            News => "icons/news.png",
        }
    }
}

/// Every icon path, for tests.
#[cfg(test)]
pub const ALL_ICONS: [Icon; 67] = {
    use Icon::*;
    [
        Bolt,
        Helm,
        Crescent,
        Wheat,
        Hammer,
        Seal,
        Owl,
        WingedHelm,
        Shell,
        Lyre,
        Trident,
        Vents,
        Ocean,
        Kelp,
        Seeps,
        Reef,
        WhaleFall,
        Polar,
        Laurel,
        Glory,
        Spring,
        Summer,
        Autumn,
        Winter,
        Fish,
        SeaBunny,
        Pause,
        Play,
        Layers,
        Cutaway,
        Codex,
        Gear,
        EyeOff,
        Globe,
        Close,
        ChevronRight,
        ChevronLeft,
        ChevronDown,
        Arrow,
        Pin,
        Conch,
        Warn,
        Check,
        EarthShake,
        Stir,
        Seed,
        Raise,
        Halcyon,
        Aeolus,
        Shelf,
        Wait,
        Producer,
        Chemo,
        Grazer,
        Predator,
        Symbiont,
        Scavenger,
        Thermo,
        Menu,
        Save,
        Trash,
        Plus,
        Edit,
        Folder,
        Exit,
        Camera,
        Chart,
    ]
};

/// Loaded icon images.
#[derive(Resource, Clone)]
pub struct Icons {
    server: AssetServer,
}

impl FromWorld for Icons {
    fn from_world(world: &mut World) -> Self {
        Icons {
            server: world.resource::<AssetServer>().clone(),
        }
    }
}

impl Icons {
    pub fn get(&self, icon: Icon) -> Handle<Image> {
        self.server.load(crate::mods::asset(icon.path()))
    }

    /// An icon image node, `size` pixels square, tinted.
    pub fn node(&self, icon: Icon, size: f32, color: Color) -> impl Bundle + use<> {
        (
            ImageNode::new(self.get(icon)).with_color(color),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
        )
    }

    /// An icon in a rounded tinted tile.
    pub fn tile(&self, icon: Icon, tile: f32, color: Color, radius: f32) -> impl Bundle + use<> {
        let icon_size = (tile * 0.56).round();
        (
            Node {
                width: px(tile),
                height: px(tile),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(radius)),
                ..default()
            },
            BackgroundColor(alpha(color, 0.16)),
            children![self.node(icon, icon_size, color)],
        )
    }
}

/// A rounded panel with a hairline border.
pub fn panel_node(radius: f32) -> Node {
    Node {
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(px(radius)),
        ..default()
    }
}

/// Text in a colour.
pub fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s), font(size), TextColor(color))
}

/// Bold-ish text for headings.
pub fn heading(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    let mut f = font(size);
    f.weight = FontWeight::BOLD;
    (Text::new(s), f, TextColor(color))
}

/// Small uppercase-style label (tracking is not available, so plain small caps by convention).
pub fn label(s: impl Into<String>, color: Color) -> impl Bundle {
    let mut f = font(11.0);
    f.weight = FontWeight::SEMIBOLD;
    (
        Text::new(crate::i18n::upper(&s.into())),
        f,
        TextColor(color),
    )
}

/// A pill-shaped chip: outlined (for tiers) or filled with a tint (for kinds).
pub fn chip(s: impl Into<String>, color: Color, outlined: bool) -> impl Bundle {
    let mut f = font(11.0);
    f.weight = FontWeight::SEMIBOLD;
    (
        Node {
            padding: UiRect::axes(px(7), px(1)),
            border: UiRect::all(px(if outlined { 1.0 } else { 0.0 })),
            border_radius: BorderRadius::all(px(999)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(if outlined {
            Color::NONE
        } else {
            alpha(color, 0.16)
        }),
        BorderColor::all(alpha(color, 0.6)),
        children![(Text::new(s), f, TextColor(color))],
    )
}

/// A horizontal bar, `fraction` full.
pub fn bar(fraction: f32, color: Color, height: f32) -> impl Bundle {
    (
        Node {
            height: px(height),
            flex_grow: 1.0,
            border_radius: BorderRadius::all(px(height / 2.0)),
            ..default()
        },
        BackgroundColor(alpha(LINE_STRONG, 0.35)),
        children![(
            Node {
                width: percent((fraction.clamp(0.0, 1.0) * 100.0).max(0.0)),
                height: percent(100),
                border_radius: BorderRadius::all(px(height / 2.0)),
                ..default()
            },
            BackgroundColor(color),
        )],
    )
}

/// How a button colours itself. `active` is used while its `UiAction` is the current choice.
#[derive(Component, Clone, Copy)]
pub struct ButtonLook {
    pub normal: Color,
    pub hover: Color,
    pub active: Color,
    /// Border colour, normal and active.
    pub border: Color,
    pub border_active: Color,
}

impl ButtonLook {
    /// Transparent until hovered.
    pub const GHOST: ButtonLook = ButtonLook {
        normal: Color::NONE,
        hover: Color::srgba(0.31, 0.82, 0.773, 0.18),
        active: Color::srgba(0.55, 0.78, 1.0, 0.16),
        border: Color::NONE,
        border_active: Color::NONE,
    };
    /// Faint card with a border.
    pub const CARD: ButtonLook = ButtonLook {
        normal: CARD,
        hover: Color::srgba(0.31, 0.82, 0.773, 0.14),
        active: Color::srgba(0.949, 0.757, 0.306, 0.14),
        border: LINE,
        border_active: GOLD,
    };
    /// Outlined secondary action.
    pub const OUTLINE: ButtonLook = ButtonLook {
        normal: Color::NONE,
        hover: Color::srgba(0.31, 0.82, 0.773, 0.18),
        active: Color::srgba(0.55, 0.78, 1.0, 0.16),
        border: Color::srgba(0.55, 0.78, 1.0, 0.28),
        border_active: Color::srgba(0.55, 0.78, 1.0, 0.6),
    };
    /// Solid teal primary action.
    pub const PRIMARY: ButtonLook = ButtonLook {
        normal: TEAL,
        hover: Color::srgb(0.45, 0.9, 0.85),
        active: TEAL,
        border: Color::NONE,
        border_active: Color::NONE,
    };
    /// Speed buttons: teal when chosen.
    pub const SEGMENT: ButtonLook = ButtonLook {
        normal: Color::NONE,
        hover: Color::srgba(0.31, 0.82, 0.773, 0.18),
        active: Color::srgba(0.31, 0.82, 0.773, 0.45),
        border: Color::NONE,
        border_active: Color::NONE,
    };
}

/// A clickable node: add children for its contents.
pub fn button_base<A: Component>(action: A, look: ButtonLook, node: Node) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        action,
        look,
        Node {
            border: UiRect::all(px(1)),
            ..node
        },
        BackgroundColor(look.normal),
        BorderColor::all(look.border),
    )
}

/// The usual row-shaped button: radius 10, centered contents, a small gap.
pub fn row_node(height: f32) -> Node {
    Node {
        height: px(height),
        padding: UiRect::horizontal(px(12)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(8),
        border_radius: BorderRadius::all(px(10)),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Marks a node the 3D world should not react under (clicks, hover, wheel zoom).
#[derive(Component, Default)]
pub struct BlocksWorld;

/// Colour and icon for a branch of the food web.
pub fn branch_look(b: sim::Branch) -> (Icon, Color) {
    match b {
        sim::Branch::Vents => (Icon::Vents, ORANGE),
        sim::Branch::OpenOcean => (Icon::Ocean, BLUE),
        sim::Branch::Kelp => (Icon::Kelp, GREEN),
        sim::Branch::Seeps => (Icon::Seeps, VIOLET),
        sim::Branch::Reef => (Icon::Reef, PINK),
        sim::Branch::WhaleFall => (Icon::WhaleFall, BONE),
        sim::Branch::Polar => (Icon::Polar, ICE),
    }
}

/// Colour for a tier chip.
pub fn tier_color(tier: u8) -> Color {
    [SUN, GREEN, TEAL, BLUE, VIOLET, PINK][(tier as usize).min(5)]
}

/// What kind of organism a species is, for its type chip and icon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Producer,
    Chemo,
    Symbiont,
    Grazer,
    Scavenger,
    Predator,
}

impl Kind {
    pub fn of(sim: &sim::Sim, sp: usize) -> Kind {
        use sim::{Energy, Role};
        let def = &sim.data.species[sp];
        match def.role {
            Role::Producer => match def.energy {
                Some(Energy::Sulfide) | Some(Energy::Methane) => Kind::Chemo,
                _ => Kind::Producer,
            },
            Role::SymbiontHost => Kind::Symbiont,
            Role::Consumer => {
                if def.diet.first().is_some_and(|d| d.food == "detritus") {
                    Kind::Scavenger
                } else if !def.diet.is_empty()
                    && def.diet.iter().all(|d| {
                        sim.species_index(&d.food)
                            .is_some_and(|j| sim.data.species[j].role != Role::Consumer)
                    })
                {
                    Kind::Grazer
                } else {
                    Kind::Predator
                }
            }
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Kind::Producer => Icon::Producer,
            Kind::Chemo => Icon::Chemo,
            Kind::Symbiont => Icon::Symbiont,
            Kind::Grazer => Icon::Grazer,
            Kind::Scavenger => Icon::Scavenger,
            Kind::Predator => Icon::Predator,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Kind::Producer => GREEN,
            Kind::Chemo => SUN,
            Kind::Symbiont => VIOLET,
            Kind::Grazer => TEAL,
            Kind::Scavenger => SAND,
            Kind::Predator => PINK,
        }
    }

    pub fn label(self) -> String {
        crate::i18n::t(match self {
            Kind::Producer => "type-producer",
            Kind::Chemo => "type-chemo",
            Kind::Symbiont => "type-symbiont",
            Kind::Grazer => "type-grazer",
            Kind::Scavenger => "type-scavenger",
            Kind::Predator => "type-predator",
        })
    }
}

/// The icon for a species: its kind's icon, unless it has a portrait of its own.
pub fn species_icon(sim: &sim::Sim, sp: usize) -> Icon {
    match sim.data.species[sp].id.as_str() {
        "sea_bunny" => Icon::SeaBunny,
        _ => Kind::of(sim, sp).icon(),
    }
}

/// Short state word and colour for a species.
pub fn state_look(state: sim::SpeciesState) -> (String, Color) {
    use sim::SpeciesState as S;
    if crate::access::colour_safe() {
        use crate::access::okabe;
        let (key, c) = match state {
            S::Locked => ("state-locked", QUIET),
            S::Eligible => ("state-eligible", BODY),
            S::Establishing { .. } => ("state-establishing", okabe::SKY),
            S::Established => ("state-established", okabe::GREEN),
            S::Cooldown { .. } => ("state-cooldown", okabe::VERMILLION),
        };
        return (crate::i18n::t(key), c);
    }
    let (key, c) = match state {
        S::Locked => ("state-locked", QUIET),
        S::Eligible => ("state-eligible", BODY),
        S::Establishing { .. } => ("state-establishing", BLUE),
        S::Established => ("state-established", GREEN),
        S::Cooldown { .. } => ("state-cooldown", RED),
    };
    (crate::i18n::t(key), c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon has its picture in assets/icons.
    #[test]
    fn icons_exist() {
        let root = std::path::PathBuf::from(crate::sim_plugin::assets_root());
        for icon in ALL_ICONS {
            let path = root.join(icon.path());
            assert!(path.exists(), "missing {}", path.display());
        }
    }
}
