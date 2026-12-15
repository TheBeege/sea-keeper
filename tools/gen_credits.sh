#!/usr/bin/env sh
# Regenerates the third-party credits from Cargo.lock:
#   assets/credits/crates.tsv               one line per crate (name, version, license), shown in game
#   assets/credits/THIRD_PARTY_LICENSES.md  every license text, shipped next to the game
# Needs cargo-about: cargo install cargo-about --locked
# `cargo test -p sea-keeper` fails when crates.tsv is missing a crate from Cargo.lock.
# --all-features: the Steam build (the `steam` feature) ships the steamworks crates too.
set -eu
cd "$(dirname "$0")/.."
cargo fetch --locked
cargo about generate --offline -m crates/game/Cargo.toml --all-features --fail -o assets/credits/crates.tsv tools/credits/crates.hbs
# The game's own crates are credited on the About side, not as third-party software.
grep -vP '^(sea-keeper|sim|sim-cli)\t' assets/credits/crates.tsv | sed 's/  */ /g' | sort -f -o assets/credits/crates.tsv
cargo about generate --offline -m crates/game/Cargo.toml --all-features --fail -o assets/credits/THIRD_PARTY_LICENSES.md tools/credits/licenses.hbs
