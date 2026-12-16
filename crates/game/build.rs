//! Build steps that depend on the target platform.
//!
//! - Windows: embed packaging/icons/sea-keeper.ico (the website's trident icon) and the version
//!   details in sea-keeper.exe, so Explorer, the taskbar, and shortcuts show the game's icon.
//! - Steam builds on Linux load libsteam_api.so from the game's own folder, where the Steam
//!   depot puts it next to the executable (docs/steam.md). Windows already looks next to the
//!   .exe, and the macOS app points at it in the release workflow.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "windows" {
        windows_resources();
    }
    let steam = std::env::var_os("CARGO_FEATURE_STEAM").is_some();
    if steam && os == "linux" {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
}

fn windows_resources() {
    let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = dir.join("../../packaging/icons/sea-keeper.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon.to_str().expect("icon path is not UTF-8"))
        .set("ProductName", "Sea Keeper")
        .set("FileDescription", "Sea Keeper")
        .set("CompanyName", "The Sea Keeper contributors")
        .set(
            "LegalCopyright",
            "Copyright 2026 The Sea Keeper contributors",
        );
    // Only the game binary gets the resources, not tests or the Android library.
    // Fail loudly: a release without the icon is the bug this exists to prevent. On MSVC this
    // needs rc.exe from the Windows SDK; when cross-compiling, windres from mingw.
    res.compile_for("sea-keeper")
        .expect("could not compile the Windows resources (app icon)");
}
