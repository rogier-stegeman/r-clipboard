use super::{cursor_monitor, popup_config, show_window};
use std::{collections::HashMap, sync::mpsc, thread};
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow, WebviewWindowBuilder};

struct Toggle(mpsc::Sender<AppHandle>);

// WebView2 must be created outside the event handler. Serialize requests so
// two quick shortcuts cannot create two windows for the same display.
pub fn setup_popups(app: &AppHandle) {
    let (sender, receiver) = mpsc::channel::<AppHandle>();
    app.manage(Toggle(sender));
    thread::spawn(move || {
        let mut labels = HashMap::new();
        for app in receiver {
            if let Some(visible) = app
                .webview_windows()
                .values()
                .find(|w| w.is_visible().unwrap_or(false))
            {
                let _ = visible.hide();
                continue;
            }
            let destination = cursor_monitor(&app);
            let popup = destination.as_ref().and_then(|(_, monitor)| {
                popup_for_monitor(&app, *monitor.position(), &mut labels)
                    .map_err(|e| eprintln!("Could not create monitor popup: {e}"))
                    .ok()
            });
            if let Some(window) = popup.or_else(|| app.get_webview_window("main")) {
                show_window(&window, destination);
            }
        }
    });
}

pub fn toggle_window(app: &AppHandle) {
    if let Some(toggle) = app.try_state::<Toggle>() {
        let _ = toggle.0.send(app.clone());
    }
}

fn popup_for_monitor(
    app: &AppHandle,
    origin: PhysicalPosition<i32>,
    labels: &mut HashMap<PhysicalPosition<i32>, String>,
) -> tauri::Result<WebviewWindow> {
    // Drop unused WebViews after a display is disconnected or rearranged.
    // The initial main window can be reassigned to the next new display.
    if let Ok(monitors) = app.available_monitors() {
        labels.retain(|position, label| {
            if monitors.iter().any(|m| m.position() == position) {
                return true;
            }
            if label != "main" {
                if let Some(window) = app.get_webview_window(label) {
                    let _ = window.destroy();
                }
            }
            false
        });
    }
    let main_in_use = labels.values().any(|label| label == "main");
    let label = labels.entry(origin).or_insert_with(|| {
        if main_in_use {
            format!("popup-{}-{}", origin.x, origin.y)
        } else {
            "main".to_string()
        }
    });
    if let Some(window) = app.get_webview_window(label) {
        return Ok(window);
    }
    let mut config = popup_config(app)?.clone();
    config.label.clone_from(label);
    WebviewWindowBuilder::from_config(app, &config)?.build()
}
