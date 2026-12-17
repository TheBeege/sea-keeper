//! A row that scrolls sideways: the mouse wheel (up/down or sideways), a drag with the mouse or
//! a finger, or the bar under it. Used for the branch cards on the New game page, so the page
//! keeps its height on a small screen instead of wrapping the cards into a column.
//!
//! A drag that moves the row doesn't also press the card it started on: `HScrollDrag::moved`
//! is set and the click that ends the drag is ignored.

use super::theme::{LINE, QUIET, alpha};
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::events::{PointerDrag, PointerPress, PointerScroll};
use bevy::prelude::*;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};

/// How far a pointer can move, in logical px, and still count as a click.
const CLICK_SLOP: f32 = 8.0;

/// The scrolling container. Its child is the row itself.
#[derive(Component)]
#[require(ScrollPosition)]
pub struct HScroll;

/// The bar under an `HScroll`, shown only when the row is wider than the screen.
#[derive(Component)]
struct HScrollBar(Entity);

/// A drag moved a row since the last press; the click that ends it does nothing.
#[derive(Resource, Default)]
pub struct HScrollDrag {
    travel: f32,
    pub moved: bool,
}

pub struct HScrollPlugin;

impl Plugin for HScrollPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HScrollDrag>()
            .add_observer(on_wheel)
            .add_observer(on_press)
            .add_observer(on_drag)
            .add_systems(Update, show_bar);
    }
}

/// Spawns a sideways-scrolling row under `parent`, and returns the row to put the items in.
/// The items stay centred when they fit and start at the left edge when they don't.
pub fn spawn(parent: &mut ChildSpawnerCommands, max_width: f32, gap: f32) -> Entity {
    spawn_scrolled(parent, max_width, gap, 0.0)
}

/// [`spawn`], starting `scroll` logical px along (to keep a rebuilt row where it was).
pub fn spawn_scrolled(
    parent: &mut ChildSpawnerCommands,
    max_width: f32,
    gap: f32,
    scroll: f32,
) -> Entity {
    let scroller = parent
        .spawn((
            HScroll,
            ScrollPosition(Vec2::new(scroll, 0.0)),
            Node {
                width: percent(100),
                max_width: px(max_width),
                flex_shrink: 0.0,
                overflow: Overflow::scroll_x(),
                ..default()
            },
        ))
        .id();
    let row = parent
        .commands()
        .spawn((
            Node {
                // At least as wide as the view, so the items centre when they fit.
                min_width: percent(100),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                column_gap: px(gap),
                padding: UiRect::horizontal(px(4)),
                ..default()
            },
            ChildOf(scroller),
        ))
        .id();
    parent
        .spawn((
            HScrollBar(scroller),
            Scrollbar::new(scroller, ControlOrientation::Horizontal, 48.0),
            Node {
                width: percent(100),
                max_width: px(max_width),
                height: px(6),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(alpha(LINE, 0.5)),
            Visibility::Hidden,
        ))
        .with_child((
            ScrollbarThumb {
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(alpha(QUIET, 0.8)),
        ));
    row
}

/// How far the row can scroll, in logical px (0 when it fits).
fn range(node: &ComputedNode) -> f32 {
    ((node.content_size().x - node.size().x) * node.inverse_scale_factor).max(0.0)
}

fn on_wheel(
    mut ev: On<PointerScroll>,
    mut rows: Query<(&ComputedNode, &mut ScrollPosition), With<HScroll>>,
    ratio: Res<MouseScrollPixelsPerLine>,
) {
    let Ok((node, mut pos)) = rows.get_mut(ev.entity) else {
        return;
    };
    let max = range(node);
    if max <= 0.0 {
        // Nothing to scroll: let the page have the wheel.
        return;
    }
    ev.propagate(false);
    let d = ev.to_pixels(&ratio);
    // A plain wheel only goes up and down; turn that into sideways here.
    let dx = if d.x.abs() > d.y.abs() { d.x } else { d.y };
    pos.x = (pos.x - dx).clamp(0.0, max);
}

fn on_press(_ev: On<PointerPress>, mut drag: ResMut<HScrollDrag>) {
    drag.travel = 0.0;
    drag.moved = false;
}

fn on_drag(
    ev: On<PointerDrag>,
    parents: Query<&ChildOf>,
    mut rows: Query<(&ComputedNode, &mut ScrollPosition), With<HScroll>>,
    mut drag: ResMut<HScrollDrag>,
    scale: Res<UiScale>,
) {
    // The drag may start on a card or its text: find the row it belongs to.
    let Some(row) = std::iter::once(ev.entity)
        .chain(parents.iter_ancestors(ev.entity))
        .find(|e| rows.contains(*e))
    else {
        return;
    };
    let Ok((node, mut pos)) = rows.get_mut(row) else {
        return;
    };
    let max = range(node);
    if max <= 0.0 {
        return;
    }
    drag.travel += ev.delta.length();
    if drag.travel > CLICK_SLOP {
        drag.moved = true;
    }
    // The drag is in screen px; the row scrolls in interface px.
    pos.x = (pos.x - ev.delta.x / scale.0.max(0.1)).clamp(0.0, max);
}

fn show_bar(
    rows: Query<&ComputedNode, With<HScroll>>,
    mut bars: Query<(&HScrollBar, &mut Visibility)>,
) {
    for (bar, mut vis) in &mut bars {
        let want = match rows.get(bar.0) {
            Ok(node) if range(node) > 0.5 => Visibility::Inherited,
            _ => Visibility::Hidden,
        };
        vis.set_if_neq(want);
    }
}
