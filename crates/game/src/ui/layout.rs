//! Shared layout rules, so phones, tablets and desktops run the same interface.
//!
//! There is one interface for every screen. Rather than each screen checking the window for
//! itself, they all read [`Screen`]: the window's size in interface pixels (after the
//! interface scale, see `settings::fit_scale`) and the two size rules every screen follows.
//!
//! - **Short** ([`Screen::short`], under [`SHORT_H`] tall, such as a phone on its side): panels
//!   tighten up. The challenge card shows one line until tapped, the log's filters fold into
//!   one chip, the settings tabs become one sideways-scrolling row.
//! - **Narrow** ([`Screen::narrow`], too narrow for both side panels with some sea between):
//!   the side panels start folded.
//!
//! Anything taller than the room it gets goes in a [`scroll_y`] column, which scrolls with the
//! mouse wheel, a controller's stick and a finger dragged up or down (touch drags stay with
//! the panel they began on, see `touch.rs`). The top bar and the power bar fold by measuring
//! themselves (`hud::fit_top_bar`, `hud::choose_bar_look`), so they fit any width and language.
//!
//! `SEA_KEEPER_LAYOUT_CHECK` (see `layout_check.rs`) renders a screen and fails when
//! anything runs off the screen or out of its box; CI runs it at phone size.

use super::hud::{DRAWER_W, LEFT_W, SIDE};
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use bevy::window::PrimaryWindow;

/// Below this height (interface pixels) the screen counts as short.
pub const SHORT_H: f32 = 700.0;

/// The least sea worth showing between the two side panels (interface pixels).
pub const MIN_SEA_W: f32 = 480.0;

/// Below this width (interface pixels) both side panels can't fit with sea between them.
pub const NARROW_W: f32 = LEFT_W + DRAWER_W + 2.0 * SIDE + MIN_SEA_W;

/// The screen's size in interface pixels and the size rules that follow from it. Kept up to
/// date every frame, in every state, before `Update`.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct Screen {
    /// Window size divided by the interface scale.
    pub size: Vec2,
    /// Too short for the roomy layouts (see [`SHORT_H`]).
    pub short: bool,
    /// Too narrow for both side panels at once (see [`NARROW_W`]).
    pub narrow: bool,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::of(Vec2::new(1600.0, 900.0))
    }
}

impl Screen {
    /// The rules for a screen of this size (interface pixels).
    pub fn of(size: Vec2) -> Screen {
        Screen {
            size,
            short: size.y < SHORT_H,
            narrow: size.x < NARROW_W,
        }
    }
}

fn measure(
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut screen: ResMut<Screen>,
) {
    let Ok(w) = windows.single() else { return };
    if w.width() <= 0.0 || w.height() <= 0.0 {
        return;
    }
    let now = Screen::of(Vec2::new(w.width(), w.height()) / scale.0.max(0.1));
    // Only a real change counts, so screens can rebuild on `is_changed`.
    screen.set_if_neq(now);
}

/// A column that scrolls up and down when its content is taller than the room it gets.
///
/// `node` is laid out as given, except that it scrolls on the y axis and, unless it sets its
/// own, its minimum height is zero so a flex parent can shrink it below its content. Insert a
/// `ScrollPosition` after it to start somewhere other than the top (to keep the place across
/// a rebuild, for instance).
pub fn scroll_y(node: Node) -> (ScrollArea, Node) {
    let min_height = if node.min_height == Val::Auto {
        Val::Px(0.0)
    } else {
        node.min_height
    };
    (
        ScrollArea,
        Node {
            overflow: Overflow::scroll_y(),
            min_height,
            ..node
        },
    )
}

pub struct LayoutPlugin;

impl Plugin for LayoutPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Screen>()
            .add_systems(PreUpdate, measure)
            .add_plugins(super::layout_check::LayoutCheckPlugin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_is_roomy() {
        let s = Screen::of(Vec2::new(1600.0, 900.0));
        assert!(!s.short && !s.narrow);
    }

    #[test]
    fn phones_on_their_side_are_short() {
        // Phones get the smallest interface scale, 0.7. A Pixel 6 is 914 x 411 logical
        // pixels: short, but just wide enough for both side panels.
        let s = Screen::of(Vec2::new(914.0, 411.0) / 0.7);
        assert!(s.short && !s.narrow);
        // An iPhone 15, 852 x 393: short and narrow, so the side panels start folded.
        let s = Screen::of(Vec2::new(852.0, 393.0) / 0.7);
        assert!(s.short && s.narrow);
    }

    #[test]
    fn tablet_is_roomy_enough() {
        // An iPad Air on its side, 1180 x 820, at the interface's 1180/1280 fit.
        let s = Screen::of(Vec2::new(1280.0, 820.0 * 1280.0 / 1180.0));
        assert!(!s.short && !s.narrow);
    }

    #[test]
    fn scroll_column_can_shrink() {
        let (_, n) = scroll_y(Node::default());
        assert_eq!(n.min_height, Val::Px(0.0));
        assert_eq!(n.overflow, Overflow::scroll_y());
        let (_, n) = scroll_y(Node {
            min_height: Val::Px(430.0),
            ..default()
        });
        assert_eq!(n.min_height, Val::Px(430.0));
    }
}
