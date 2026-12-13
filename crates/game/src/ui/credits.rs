//! The Credits and About page of the title screen: the game's version, creator and license on
//! the left with the sounds, fonts and science it borrows; every open-source crate it is built
//! on, grouped by license, on the right.
//!
//! The crate list is `assets/credits/crates.tsv`, made from Cargo.lock by `tools/gen_credits.sh`
//! (cargo-about), which also writes every license text to
//! `assets/credits/THIRD_PARTY_LICENSES.md`. Both ship in the game's assets folder.

use super::theme::*;
use crate::i18n::{t, tf};
use crate::targs;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

/// How the game credits its creator. A name, so not translated.
pub const CREATOR: &str = "Bryan \u{201c}Beege\u{201d} Berry";
/// The game's version, from Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// Where the full license texts are, relative to the game.
const LICENSES_FILE: &str = "assets/credits/THIRD_PARTY_LICENSES.md";

/// One line per crate: name, version, SPDX license expression, tab-separated.
const CRATES: &str = include_str!("../../../../assets/credits/crates.tsv");

/// A third-party crate the game is built on.
#[derive(Debug, Clone, PartialEq)]
pub struct Crate {
    pub name: &'static str,
    pub version: &'static str,
    pub license: &'static str,
}

pub fn crates() -> Vec<Crate> {
    CRATES
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some(Crate {
                name: f.next()?.trim(),
                version: f.next()?.trim(),
                license: f.next()?.trim(),
            })
        })
        .filter(|c| !c.name.is_empty())
        .collect()
}

/// A license expression with its choices in one order, so "Apache-2.0 OR MIT" and
/// "MIT OR Apache-2.0" group together. Expressions with AND or brackets are kept as written.
fn license_key(expr: &str) -> String {
    if expr.contains('(') || expr.contains(" AND ") {
        return expr.to_string();
    }
    let mut parts: Vec<&str> = expr.split(" OR ").map(str::trim).collect();
    parts.sort_by_key(|p| (*p != "MIT", *p != "Apache-2.0", *p));
    parts.join(" OR ")
}

/// Crates grouped by license, the most used license first.
pub fn by_license(crates: &[Crate]) -> Vec<(String, Vec<&Crate>)> {
    let mut groups: Vec<(String, Vec<&Crate>)> = Vec::new();
    for c in crates {
        let key = license_key(c.license);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(c),
            None => groups.push((key, vec![c])),
        }
    }
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    groups
}

/// A panel on the left: an icon, a title, a paragraph, and fine print (citations, names) that
/// stays in its original language.
fn section(
    col: &mut ChildSpawnerCommands,
    icons: &Icons,
    icon: Icon,
    color: Color,
    title: String,
    body: String,
    fine: &[&str],
) {
    col.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::all(px(18)),
            flex_shrink: 0.0,
            ..panel_node(14.0)
        },
        BackgroundColor(PANEL),
        BorderColor::all(LINE),
    ))
    .with_children(|p| {
        p.spawn(Node {
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|h| {
            h.spawn(icons.node(icon, 18.0, color));
            h.spawn(heading(title, 18.0, INK));
        });
        p.spawn(text(body, 14.0, BODY));
        for f in fine {
            p.spawn(text(*f, 12.0, QUIET));
        }
    });
}

pub fn credits_page(r: &mut ChildSpawnerCommands, icons: &Icons) {
    let crates = crates();
    let groups = by_license(&crates);
    // The columns fill the space under the header exactly (absolute inside a growing box), so
    // the long lists scroll instead of pushing the page past the window.
    r.spawn(Node {
        width: percent(100),
        max_width: px(1400),
        flex_grow: 1.0,
        min_height: px(0),
        margin: UiRect::top(px(6)),
        ..default()
    })
    .with_children(|area| {
        area.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            column_gap: px(18),
            ..default()
        })
        .with_children(|cols| credits_columns(cols, icons, &crates, &groups));
    });
}

fn credits_columns(
    cols: &mut ChildSpawnerCommands,
    icons: &Icons,
    crates: &[Crate],
    groups: &[(String, Vec<&Crate>)],
) {
    {
        // About, and everything that isn't code.
        cols.spawn((
            ScrollArea,
            Node {
                width: px(520),
                flex_shrink: 0.0,
                min_height: px(0),
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .with_children(|col| {
            col.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    padding: UiRect::all(px(20)),
                    flex_shrink: 0.0,
                    ..panel_node(14.0)
                },
                BackgroundColor(alpha(TEAL, 0.08)),
                BorderColor::all(alpha(TEAL, 0.45)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|h| {
                    h.spawn(icons.node(Icon::Trident, 26.0, TEAL));
                    h.spawn(heading(t("menu-title"), 30.0, INK));
                });
                p.spawn(text(
                    tf("credits-version", &targs! { "version" => VERSION }),
                    14.0,
                    TEAL_SOFT,
                ));
                p.spawn(Node {
                    height: px(6),
                    ..default()
                });
                p.spawn(label(t("credits-created-by"), QUIET));
                p.spawn(heading(CREATOR, 22.0, GOLD_SOFT));
                p.spawn(Node {
                    height: px(6),
                    ..default()
                });
                p.spawn(text(t("credits-license"), 14.0, BODY));
                p.spawn(text(
                    "Copyright (c) 2026 The Sea Keeper contributors · MIT License",
                    12.0,
                    QUIET,
                ));
                p.spawn(text(REPOSITORY, 12.0, QUIET));
                p.spawn(text(t("credits-made-with"), 14.0, BODY));
            });
            section(
                col,
                icons,
                Icon::Conch,
                VIOLET,
                t("credits-sounds"),
                t("credits-sounds-body"),
                &[
                    "NOAA Office of National Marine Sanctuaries and U.S. Navy. SanctSound Raw \
                     Passive Acoustic Data. NOAA National Centers for Environmental Information. \
                     https://doi.org/10.25921/saca-sp25",
                ],
            );
            section(
                col,
                icons,
                Icon::Globe,
                BLUE,
                t("credits-fonts"),
                t("credits-fonts-body"),
                &[
                    "Noto Sans, Noto Sans Arabic, Noto Sans Devanagari, Noto Sans KR, Noto Sans SC",
                    "Copyright 2012-2022 The Noto Project Authors · SIL Open Font License 1.1",
                ],
            );
            section(
                col,
                icons,
                Icon::Codex,
                GREEN,
                t("credits-science"),
                t("credits-science-body"),
                &[
                    "K. van den Doel. Physically based models for liquid sounds. ACM Transactions \
                     on Applied Perception 2(4), 2005.",
                ],
            );
            section(
                col,
                icons,
                Icon::Laurel,
                GOLD,
                t("credits-thanks"),
                t("credits-thanks-body"),
                &[],
            );
        });
        // Every crate, by license.
        cols.spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                padding: UiRect::all(px(20)),
                min_height: px(0),
                max_height: percent(100),
                ..panel_node(16.0)
            },
            BackgroundColor(PANEL),
            BorderColor::all(LINE),
        ))
        .with_children(|p| {
            p.spawn(Node {
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|h| {
                h.spawn(icons.node(Icon::Gear, 18.0, TEAL));
                h.spawn(heading(t("credits-software"), 18.0, INK));
            });
            p.spawn(text(
                tf(
                    "credits-software-body",
                    &targs! { "count" => crates.len() as i64 },
                ),
                14.0,
                BODY,
            ));
            p.spawn(text(
                tf("credits-licenses-file", &targs! { "file" => LICENSES_FILE }),
                13.0,
                QUIET,
            ));
            p.spawn((
                ScrollArea,
                Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(14),
                    margin: UiRect::top(px(6)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|list| {
                for (license, members) in groups {
                    list.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|g| {
                        g.spawn(Node {
                            column_gap: px(8),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|h| {
                            h.spawn(heading(license.clone(), 14.0, TEAL_SOFT));
                            h.spawn(chip(members.len().to_string(), TEAL, true));
                        });
                        let names: Vec<String> = members
                            .iter()
                            .map(|c| format!("{} {}", c.name, c.version))
                            .collect();
                        g.spawn(text(names.join(" · "), 12.0, QUIET));
                    });
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_list_parses() {
        let all = crates();
        assert!(all.len() > 100, "only {} crates in crates.tsv", all.len());
        assert!(all.iter().any(|c| c.name == "bevy"));
        assert!(
            all.iter()
                .all(|c| !c.version.is_empty() && !c.license.is_empty())
        );
        // The game's own crates are not third-party.
        assert!(
            !all.iter()
                .any(|c| c.name == "sea-keeper" || c.name == "sim")
        );
    }

    /// crates.tsv lists versions that Cargo.lock still has. When this fails, a dependency was
    /// updated: run tools/gen_credits.sh.
    #[test]
    fn crate_list_matches_cargo_lock() {
        let lock =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
                .unwrap();
        let mut locked = std::collections::HashSet::new();
        let mut name = None;
        for line in lock.lines() {
            if let Some(n) = line.strip_prefix("name = ") {
                name = Some(n.trim_matches('"').to_string());
            } else if let (Some(v), Some(n)) = (line.strip_prefix("version = "), name.take()) {
                locked.insert((n, v.trim_matches('"').to_string()));
            }
        }
        let stale: Vec<String> = crates()
            .iter()
            .filter(|c| !locked.contains(&(c.name.to_string(), c.version.to_string())))
            .map(|c| format!("{} {}", c.name, c.version))
            .collect();
        assert!(
            stale.is_empty(),
            "crates.tsv is out of date (run tools/gen_credits.sh): {stale:?}"
        );
        let bevy = lock
            .split("[[package]]")
            .find(|p| p.contains("name = \"bevy\"\n"))
            .unwrap();
        assert!(
            crates()
                .iter()
                .any(|c| c.name == "bevy" && bevy.contains(&format!("version = \"{}\"", c.version))),
            "crates.tsv has a different Bevy than Cargo.lock: run tools/gen_credits.sh"
        );
    }

    #[test]
    fn licenses_group_regardless_of_order() {
        assert_eq!(license_key("Apache-2.0 OR MIT"), "MIT OR Apache-2.0");
        assert_eq!(
            license_key("Zlib OR Apache-2.0 OR MIT"),
            "MIT OR Apache-2.0 OR Zlib"
        );
        assert_eq!(license_key("Apache-2.0 AND MIT"), "Apache-2.0 AND MIT");
    }
}
