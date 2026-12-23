use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalRect, PhysicalSize,
    WebviewWindow,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{Builder, ShortcutState};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{setup_popups, toggle_window};

static LAST_SHOWN: Mutex<Option<Instant>> = Mutex::new(None);
static FOCUS_CHANGE: AtomicUsize = AtomicUsize::new(0);

// Match Tauri's asynchronous hide command so GTK can finish handling Escape.
#[tauri::command(async)]
pub fn hide_popup(window: WebviewWindow) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())?;
    #[cfg(windows)]
    windows::set_memory_target(&window, false);
    Ok(())
}

pub fn focus_changed(window: WebviewWindow, focused: bool) {
    let change = FOCUS_CHANGE.fetch_add(1, Ordering::Relaxed) + 1;
    // Explicit hides also generate a blur. Don't hide or trim the popup twice.
    if focused || !window.is_visible().unwrap_or(true) {
        return;
    }
    let grace = LAST_SHOWN
        .lock()
        .ok()
        .and_then(|guard| *guard)
        .and_then(|t| Duration::from_millis(400).checked_sub(t.elapsed()));
    let Some(remaining) = grace else {
        let _ = hide_popup(window);
        return;
    };

    // Focus can bounce while a popup opens. Dismiss a genuine early blur
    // only if focus didn't return and no other popup opened in the meantime.
    thread::spawn(move || {
        thread::sleep(remaining);
        let _ = window.app_handle().clone().run_on_main_thread(move || {
            if FOCUS_CHANGE.load(Ordering::Relaxed) == change {
                let _ = hide_popup(window);
            }
        });
    });
}

#[tauri::command]
pub fn get_autostart_status(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_autostart(enabled: bool, app: AppHandle) -> Result<(), String> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())
}

fn wayland() -> bool {
    cfg!(target_os = "linux")
        && (std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
            || std::env::var_os("WAYLAND_DISPLAY").is_some())
}

struct ShortcutLabel(String);

#[tauri::command]
pub fn desktop_status(app: AppHandle) -> (Option<String>, bool) {
    let shortcut = app
        .try_state::<ShortcutLabel>()
        .map(|label| label.0.clone());
    (shortcut, !wayland())
}

pub fn register_shortcut(app: &AppHandle) -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    if wayland() {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(err) = wayland_shortcut(&handle).await {
                eprintln!("Desktop shortcut unavailable: {err}");
            }
        });
        return Ok(());
    }

    let plugin = Builder::new()
        .with_shortcut("CmdOrCtrl+Shift+V")
        .expect("Invalid clipboard shortcut")
        .with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed {
                toggle_window(app);
            }
        })
        .build();
    app.plugin(plugin)?;
    let label = if cfg!(target_os = "macos") {
        "Cmd+Shift+V"
    } else {
        "Ctrl+Shift+V"
    };
    app.manage(ShortcutLabel(label.into()));
    Ok(())
}

#[cfg(target_os = "linux")]
async fn wayland_shortcut(app: &AppHandle) -> ashpd::Result<()> {
    use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
    use futures_util::StreamExt;

    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session().await?;
    let mut events = portal.receive_activated().await?;
    let shortcut =
        NewShortcut::new("toggle", "Toggle clipboard history").preferred_trigger("CTRL+SHIFT+v");
    let bindings = portal
        .bind_shortcuts(&session, &[shortcut], None)
        .await?
        .response()?;
    if let Some(binding) = bindings.shortcuts().iter().find(|s| s.id() == "toggle") {
        app.manage(ShortcutLabel(binding.trigger_description().to_owned()));
        let _ = app.emit("shortcut-registered", ());
        while let Some(event) = events.next().await {
            if event.shortcut_id() == "toggle" {
                toggle_window(app);
            }
        }
    }
    session.close().await
}

fn popup_size(
    logical: LogicalSize<f64>,
    scale: f64,
    available: PhysicalSize<u32>,
) -> PhysicalSize<u32> {
    let size = logical.to_physical::<u32>(scale);
    PhysicalSize::new(
        size.width.min(available.width),
        size.height.min(available.height),
    )
}

fn popup_position(
    cursor: PhysicalPosition<f64>,
    area: &PhysicalRect<i32, u32>,
    outer: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let left = area.position.x;
    let top = area.position.y;
    let right = left + area.size.width.saturating_sub(outer.width) as i32;
    let bottom = top + area.size.height.saturating_sub(outer.height) as i32;
    let x = cursor.x as i32 - outer.width as i32 / 2;
    let mut y = cursor.y as i32 + 10;
    if y > bottom {
        y = cursor.y as i32 - outer.height as i32 - 10;
    }
    PhysicalPosition::new(x.clamp(left, right), y.clamp(top, bottom))
}

fn cursor_monitor(app: &AppHandle) -> Option<(PhysicalPosition<f64>, tauri::Monitor)> {
    let cursor = app.cursor_position().ok()?;
    let monitor = app.monitor_from_point(cursor.x, cursor.y).ok()??;
    Some((cursor, monitor))
}

fn popup_config(app: &AppHandle) -> tauri::Result<&tauri::utils::config::WindowConfig> {
    app.config()
        .app
        .windows
        .iter()
        .find(|config| config.label == "main")
        .ok_or(tauri::Error::WindowNotFound)
}

fn position_window(
    window: &WebviewWindow,
    cursor: PhysicalPosition<f64>,
    monitor: &tauri::Monitor,
) -> tauri::Result<()> {
    let area = monitor.work_area();
    let config = popup_config(window.app_handle())?;
    let target = popup_size(
        LogicalSize::new(config.width, config.height),
        monitor.scale_factor(),
        area.size,
    );

    // Position the full window, including any native frame. Before the first
    // show GTK may only report a 1x1 placeholder.
    let mut outer = window.outer_size()?;
    if outer.width <= 1 || outer.height <= 1 {
        outer = target;
    }
    window.set_position(popup_position(cursor, area, outer))?;

    #[cfg(windows)]
    {
        // Let Windows handle the monitor change first. Only correct the client
        // area if it kept the wrong size, then use the actual frame for placement.
        if window.inner_size()? != target {
            window.set_size(target)?;
        }
        let scaled_outer = window.outer_size()?;
        if scaled_outer != outer {
            window.set_position(popup_position(cursor, area, scaled_outer))?;
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn toggle_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = hide_popup(window);
        return;
    }
    show_window(&window, cursor_monitor(app));
}

fn show_window(
    window: &WebviewWindow,
    destination: Option<(PhysicalPosition<f64>, tauri::Monitor)>,
) {
    if let Some((cursor, monitor)) = destination {
        let _ = position_window(window, cursor, &monitor);
    }
    FOCUS_CHANGE.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut guard) = LAST_SHOWN.lock() {
        *guard = Some(Instant::now());
    }
    #[cfg(target_os = "macos")]
    let _ = window.app_handle().show();
    #[cfg(windows)]
    windows::set_memory_target(window, true);
    if window.show().is_err() {
        #[cfg(windows)]
        windows::set_memory_target(window, false);
        return;
    }
    let _ = window.set_focus();
    let _ = window.emit_to(window.label(), "window-shown", ());
}

pub fn paste_selection(app: &AppHandle) -> Result<(), String> {
    for window in app.webview_windows().into_values() {
        if window.is_visible().map_err(|e| e.to_string())? {
            hide_popup(window)?;
        }
    }
    // Hiding only the window on macOS leaves our app as the keyboard target.
    #[cfg(target_os = "macos")]
    app.hide().map_err(|e| e.to_string())?;

    // XWayland cannot reliably identify or send keys to a native Wayland target.
    if wayland() {
        return Ok(());
    }
    let handle = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        let windows = handle.webview_windows();
        if !windows.is_empty()
            && !windows
                .values()
                .any(|window| window.is_visible().unwrap_or(true))
        {
            #[cfg(target_os = "linux")]
            if !std::process::Command::new("xdotool")
                .args(["key", "--clearmodifiers", "ctrl+v"])
                .status()
                .is_ok_and(|status| status.success())
            {
                eprintln!("Automatic paste unavailable. The selection is on the clipboard.");
            }
            #[cfg(any(windows, target_os = "macos"))]
            let _ = handle.run_on_main_thread(|| {
                if let Err(err) = send_paste() {
                    eprintln!("Automatic paste unavailable: {err}");
                }
            });
        }
    });
    Ok(())
}

#[cfg(any(windows, target_os = "macos"))]
fn send_paste() -> Result<(), Box<dyn std::error::Error>> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};

    let mut keyboard = Enigo::new(&Settings::default())?;
    #[cfg(windows)]
    let (modifier, key) = (Key::Control, Key::V);
    #[cfg(target_os = "macos")]
    let (modifier, key) = (Key::Meta, Key::Unicode('v'));

    keyboard.key(modifier, Direction::Press)?;
    let result = keyboard.key(key, Direction::Click);
    keyboard.key(modifier, Direction::Release)?;
    result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_placement_includes_the_native_frame_after_a_scale_change() {
        let area = PhysicalRect {
            position: PhysicalPosition::new(-3840, -360),
            size: PhysicalSize::new(3840, 2100),
        };
        let cursor = PhysicalPosition::new(-5.0, 1700.0);
        let popup = LogicalSize::new(380.0, 550.0);
        assert_eq!(
            popup_size(popup, 1.0, area.size),
            PhysicalSize::new(380, 550)
        );
        assert_eq!(
            popup_size(popup, 1.5, area.size),
            PhysicalSize::new(570, 825)
        );

        // A 380x550 popup at 150% has a 570x825 client area. The native
        // frame also needs to fit above the taskbar and left of the next display.
        let outer = PhysicalSize::new(594, 839);
        assert_eq!(
            popup_position(cursor, &area, outer),
            PhysicalPosition::new(-594, 851)
        );
    }
}
