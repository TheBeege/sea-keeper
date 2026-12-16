//! The game's icon on its own window: the title bar and taskbar on Windows, and the window
//! switcher on X11. The .exe, MSI, macOS app, Linux packages, and phones carry the icon in their
//! packaging (packaging/icons, made by tools/gen_icon.py); this covers the running window, which
//! winit otherwise leaves blank. macOS ignores window icons and uses the app bundle's.

use bevy::prelude::*;

pub struct AppIconPlugin;

impl Plugin for AppIconPlugin {
    fn build(&self, _app: &mut App) {
        #[cfg(not(any(target_os = "android", target_os = "ios", target_os = "macos")))]
        _app.add_systems(Update, desktop::set_window_icon);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios", target_os = "macos")))]
mod desktop {
    use bevy::prelude::*;
    use bevy::window::PrimaryWindow;
    use bevy::winit::WINIT_WINDOWS;
    use winit::window::Icon;

    /// The 256 px icon, the same trident as the website's.
    const ICON_PNG: &[u8] =
        include_bytes!("../../../packaging/icons/hicolor/256x256/sea-keeper.png");

    fn icon() -> Option<Icon> {
        let img = image::load_from_memory_with_format(ICON_PNG, image::ImageFormat::Png)
            .ok()?
            .into_rgba8();
        let (w, h) = img.dimensions();
        Icon::from_rgba(img.into_raw(), w, h).ok()
    }

    /// Runs each frame until the winit window exists, then sets the icon once.
    /// `NonSendMarker` keeps it on the main thread, where winit wants it.
    pub fn set_window_icon(
        mut done: Local<bool>,
        primary: Query<Entity, With<PrimaryWindow>>,
        _main_thread: bevy::ecs::system::NonSendMarker,
    ) {
        if *done {
            return;
        }
        let Ok(entity) = primary.single() else {
            return;
        };
        WINIT_WINDOWS.with_borrow(|windows| {
            let Some(window) = windows.get_window(entity) else {
                return;
            };
            *done = true;
            let Some(icon) = icon() else {
                warn!("could not decode the window icon");
                return;
            };
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowExtWindows;
                window.set_taskbar_icon(Some(icon.clone()));
            }
            window.set_window_icon(Some(icon));
        });
    }
}
