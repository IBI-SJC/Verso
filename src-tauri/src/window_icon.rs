use std::ptr::null;

use tauri::{
    plugin::{Builder, TauriPlugin},
    Runtime, Window,
};
use windows_sys::Win32::{
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IDI_APPLICATION, IMAGE_ICON, WM_SETICON,
    },
};

/// Põe em cada janela o ícone desenhado para o tamanho exato da barra de título e da
/// barra de tarefas. O Tauri põe um só, de 32 px, e o Windows borra ao encolher.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("window-icon")
        .on_window_ready(set_icons)
        .build()
}

fn set_icons<R: Runtime>(window: Window<R>) {
    let (Ok(hwnd), Ok(scale)) = (window.hwnd(), window.scale_factor()) else {
        return;
    };

    for (kind, size) in [(ICON_SMALL, 16.0), (ICON_BIG, 24.0)] {
        let size = (size * scale).round() as i32;
        unsafe {
            // IDI_APPLICATION é o número com que o tauri-build grava o icon.ico no executável.
            let icon = LoadImageW(
                GetModuleHandleW(null()),
                IDI_APPLICATION,
                IMAGE_ICON,
                size,
                size,
                0,
            );
            if !icon.is_null() {
                SendMessageW(hwnd.0, WM_SETICON, kind as usize, icon as isize);
            }
        }
    }
}
