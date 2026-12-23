use super::{cursor_monitor, hide_popup, popup_config, show_window};
use std::{sync::mpsc, thread};
use tauri::{AppHandle, Manager, Monitor, WebviewWindow, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use windows_core::Interface;

struct Toggle(mpsc::Sender<AppHandle>);

pub(super) fn set_memory_target(window: &WebviewWindow, active: bool) {
    let target = if active {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    };
    // SAFETY: with_webview runs on the UI thread that owns the COM controller.
    // Older runtimes without ICoreWebView2_19 keep their default memory policy.
    let _ = window.with_webview(move |webview| unsafe {
        if let Ok(core) = webview.controller().CoreWebView2() {
            if let Ok(view) = core.cast::<ICoreWebView2_19>() {
                let _ = view.SetMemoryUsageTargetLevel(target);
            }
        }
    });
}

// WebView2 must be created outside the event handler. Serialize requests so
// two quick shortcuts cannot create two windows for the same scale.
pub fn setup_popups(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        set_memory_target(&window, false);
    }
    let (sender, receiver) = mpsc::channel::<AppHandle>();
    app.manage(Toggle(sender));
    thread::spawn(move || {
        let mut main_dpi = None;
        for app in receiver {
            if let Some(visible) = app
                .webview_windows()
                .into_values()
                .find(|w| w.is_visible().unwrap_or(false))
            {
                let _ = hide_popup(visible);
                continue;
            }
            let destination = cursor_monitor(&app);
            let popup = destination.as_ref().and_then(|(_, monitor)| {
                popup_for_scale(&app, monitor, &mut main_dpi)
                    .map_err(|e| eprintln!("Could not create popup: {e}"))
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

fn monitor_dpi(monitor: &Monitor) -> u32 {
    // Windows reports scale as the effective DPI divided by 96.
    (monitor.scale_factor() * 96.0).round() as u32
}

fn popup_label(dpi: u32, main_dpi: u32) -> String {
    if dpi == main_dpi {
        "main".to_string()
    } else {
        format!("popup-{dpi}")
    }
}

fn popup_for_scale(
    app: &AppHandle,
    monitor: &Monitor,
    main_dpi: &mut Option<u32>,
) -> tauri::Result<WebviewWindow> {
    let dpi = monitor_dpi(monitor);
    let main_dpi = main_dpi.get_or_insert(dpi);

    // Reassign the initial window if its scale disappears. Keep secondary
    // windows while at least one display still needs their scale.
    if let Ok(monitors) = app.available_monitors() {
        let scales: Vec<_> = monitors.iter().map(monitor_dpi).collect();
        if !scales.contains(main_dpi) {
            *main_dpi = dpi;
        }
        for (label, window) in app.webview_windows() {
            if label.starts_with("popup-")
                && !scales
                    .iter()
                    .any(|&scale| popup_label(scale, *main_dpi) == label)
            {
                let _ = window.destroy();
            }
        }
    }

    let label = popup_label(dpi, *main_dpi);
    if let Some(window) = app.get_webview_window(&label) {
        return Ok(window);
    }
    let mut config = popup_config(app)?.clone();
    config.label = label;
    WebviewWindowBuilder::from_config(app, &config)?.build()
}
