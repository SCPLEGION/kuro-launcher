use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::capture;
use crate::storage::load_settings;

const TRAY_ID: &str = "kuro-tray";

pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Kuro")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| handle_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let clips_on = load_settings(app).capture.clips_enabled;
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "show", crate::tr!("Ouvrir Kuro", "Open Kuro"), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &CheckMenuItem::with_id(app, "clips", crate::tr!("Clips activés", "Clipping enabled"), true, clips_on, None::<&str>)?,
            &MenuItem::with_id(app, "save_clip", crate::tr!("Sauvegarder un clip", "Save clip"), clips_on, None::<&str>)?,
            &MenuItem::with_id(app, "screenshot", crate::tr!("Prendre un screenshot", "Take screenshot"), true, None::<&str>)?,
            &MenuItem::with_id(app, "captures", crate::tr!("Ouvrir le dossier des captures", "Open captures folder"), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", crate::tr!("Quitter", "Quit"), true, None::<&str>)?,
        ],
    )
}

/// Rebuilds the menu so its checkbox and enabled items match the settings.
pub fn refresh(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), build_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "show" => show_main(app),
        "clips" => {
            let enabled = !load_settings(app).capture.clips_enabled;
            let _ = capture::set_clips_enabled(app, enabled);
        }
        "save_clip" => {
            let app = app.clone();
            std::thread::spawn(move || capture::save_clip_with_feedback(&app));
        }
        "screenshot" => {
            let app = app.clone();
            std::thread::spawn(move || capture::screenshot_with_feedback(&app));
        }
        "captures" => {
            let _ = capture::open_captures_folder(app);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}
