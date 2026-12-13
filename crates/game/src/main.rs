//! Desktop entry point. The game itself is the `sea_keeper` library (see `lib.rs`).

// No console window behind the game on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sea_keeper::main();
}
