//! Steam builds on Linux load libsteam_api.so from the game's own folder, where the Steam
//! depot puts it next to the executable (docs/steam.md). Windows already looks next to the
//! .exe, and the macOS app points at it in the release workflow.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let steam = std::env::var_os("CARGO_FEATURE_STEAM").is_some();
    let linux = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "linux");
    if steam && linux {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
}
