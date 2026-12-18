mod history;

use history::{ClipItem, History};
use std::fs;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::Duration;
use tauri::{Emitter, Manager};

fn history(app: &tauri::AppHandle) -> Result<MutexGuard<'_, History>, String> {
    app.state::<Mutex<History>>()
        .inner()
        .lock()
        .map_err(|_| "Clipboard history is unavailable".to_string())
}

fn encode_png(width: u32, height: u32, rgba_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut vec = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut vec, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(rgba_bytes)
            .map_err(|e| e.to_string())?;
    }
    Ok(vec)
}

fn read_png_to_rgba(png: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let decoder = png::Decoder::new(png);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    Some((info.width, info.height, buf))
}

fn simple_hash(bytes: &[u8]) -> u64 {
    let mut hash = 5381u64;
    hash = hash.wrapping_mul(33).wrapping_add(bytes.len() as u64);

    let first_len = bytes.len().min(1000);
    for i in 0..first_len {
        hash = hash.wrapping_mul(33).wrapping_add(bytes[i] as u64);
    }

    if bytes.len() > 1000 {
        let start = bytes.len() - 1000;
        for i in start..bytes.len() {
            hash = hash.wrapping_mul(33).wrapping_add(bytes[i] as u64);
        }
    }
    hash
}

#[cfg(target_os = "linux")]
fn get_mouse_position() -> Option<(i32, i32)> {
    let output = Command::new("xdotool")
        .arg("getmouselocation")
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut x = None;
    let mut y = None;
    for part in stdout.split_whitespace() {
        if part.starts_with("x:") {
            x = part[2..].parse::<i32>().ok();
        } else if part.starts_with("y:") {
            y = part[2..].parse::<i32>().ok();
        }
    }
    match (x, y) {
        (Some(x), Some(y)) => Some((x, y)),
        _ => None,
    }
}

fn toggle_window(app_handle: &tauri::AppHandle) {
    if let Some(window) = app_handle.get_webview_window("main") {
        let is_visible = window.is_visible().unwrap_or(false);
        if is_visible {
            let _ = window.hide();
        } else {
            #[cfg(target_os = "linux")]
            if let Some((mx, my)) = get_mouse_position() {
                if let Ok(Some(monitor)) = window.current_monitor() {
                    let screen_size = monitor.size();
                    let screen_w = screen_size.width as i32;
                    let screen_h = screen_size.height as i32;

                    let win_w = 380;
                    let win_h = 550;

                    // Center window horizontally on mouse, offset 10px below
                    let mut win_x = mx - win_w / 2;
                    let mut win_y = my + 10;

                    // Boundary checks
                    if win_x + win_w > screen_w {
                        win_x = screen_w - win_w - 10;
                    }
                    if win_x < 10 {
                        win_x = 10;
                    }
                    if win_y + win_h > screen_h {
                        // Place it above mouse cursor instead
                        win_y = my - win_h - 10;
                    }
                    if win_y < 10 {
                        win_y = 10;
                    }

                    let _ = window.set_position(tauri::Position::Physical(
                        tauri::PhysicalPosition::new(win_x, win_y),
                    ));
                }
            }
            let _ = window.show();
            #[cfg(not(target_os = "linux"))]
            let _ = window.set_focus();
            // Use xdotool to force focus on X11 — Tauri's set_focus() is a polite
            // request that GNOME's focus-stealing prevention often ignores.
            let app_for_focus = app_handle.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(80));
                // Force X11 focus by window title
                #[cfg(target_os = "linux")]
                let _ = Command::new("xdotool")
                    .args(&["search", "--name", "r-clipboard", "windowfocus", "--sync"])
                    .output();
                // Also emit event so JS can grab input focus to the search field
                let _ = app_for_focus.emit("window-shown", ());
            });
        }
    }
}

fn execute_paste() {
    #[cfg(target_os = "linux")]
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(80));
        let _ = Command::new("xdotool")
            .args(&["key", "--clearmodifiers", "ctrl+v"])
            .output();
    });
}

fn monitor_clipboard(app_handle: tauri::AppHandle) {
    let mut clipboard = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to initialize clipboard: {:?}", e);
            return;
        }
    };

    let mut last_text = String::new();
    let mut last_image_hash = 0u64;

    if let Ok(text) = clipboard.get_text() {
        last_text = text;
    } else if let Ok(image) = clipboard.get_image() {
        last_image_hash = simple_hash(&image.bytes);
    }

    loop {
        thread::sleep(Duration::from_millis(500));

        let saved = if let Ok(text) = clipboard.get_text() {
            if text.is_empty() || text == last_text {
                continue;
            }
            last_text = text;
            history(&app_handle)
                .and_then(|mut db| db.save_text(&last_text).map_err(|e| e.to_string()))
        } else if let Ok(image) = clipboard.get_image() {
            let hash = simple_hash(&image.bytes);
            if hash == last_image_hash {
                continue;
            }
            last_image_hash = hash;
            encode_png(image.width as u32, image.height as u32, &image.bytes).and_then(|png| {
                history(&app_handle)?
                    .save_image(&png, image.width as u32, image.height as u32)
                    .map_err(|e| e.to_string())
            })
        } else {
            continue;
        };
        if saved.is_ok() {
            let _ = app_handle.emit("history-updated", ());
        } else {
            eprintln!("Could not save clipboard item");
        }
    }
}

// Commands

#[tauri::command]
fn get_history(app: tauri::AppHandle) -> Result<Vec<ClipItem>, String> {
    history(&app)?.items().map_err(|e| e.to_string())
}

#[tauri::command]
fn is_history_persistent(app: tauri::AppHandle) -> Result<bool, String> {
    Ok(history(&app)?.persistent)
}

#[tauri::command]
fn delete_item(id: i64, app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.delete(id).map_err(|e| e.to_string())?;
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn toggle_pin(id: i64, app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.toggle_pin(id).map_err(|e| e.to_string())?;
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn clear_all(app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.clear_unpinned().map_err(|e| e.to_string())?;
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn select_item(id: i64, app: tauri::AppHandle) -> Result<(), String> {
    let text = history(&app)?.text(id).map_err(|e| e.to_string())?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    if let Some(text) = text {
        clipboard.set_text(text).map_err(|e| e.to_string())?;
    } else {
        let png = history(&app)?.image(id).map_err(|e| e.to_string())?;
        let (width, height, bytes) = read_png_to_rgba(&png).ok_or("Invalid clipboard image")?;
        clipboard
            .set_image(arboard::ImageData {
                width: width as usize,
                height: height as usize,
                bytes: bytes.into(),
            })
            .map_err(|e| e.to_string())?;
    }

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }

    execute_paste();
    Ok(())
}

#[tauri::command]
fn select_emoji(text: String, app: tauri::AppHandle) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(text).map_err(|e| e.to_string())?;

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }

    execute_paste();
    Ok(())
}

#[tauri::command]
fn get_image_base64(id: i64, app: tauri::AppHandle) -> Result<String, String> {
    use base64::Engine;
    let bytes = history(&app)?.image(id).map_err(|e| e.to_string())?;
    let b64 = base64::prelude::BASE64_STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{}", b64))
}

fn get_autostart_path() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".config/autostart/r-clipboard.desktop"))
}

#[tauri::command]
fn get_autostart_status() -> bool {
    get_autostart_path().map(|p| p.exists()).unwrap_or(false)
}

#[tauri::command]
fn toggle_autostart(enabled: bool) -> Result<(), String> {
    let desktop_path = get_autostart_path().ok_or("Could not resolve home directory")?;

    if enabled {
        let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe_path.to_string_lossy();

        let autostart_dir = desktop_path.parent().unwrap();
        let _ = fs::create_dir_all(autostart_dir);

        let content = format!(
            "[Desktop Entry]\n\
            Type=Application\n\
            Name=r-clipboard\n\
            Comment=Clipboard History Manager\n\
            Exec={} --daemon\n\
            Terminal=false\n\
            X-GNOME-Autostart-enabled=true\n",
            exe_str
        );
        fs::write(&desktop_path, content).map_err(|e| e.to_string())?;
    } else {
        if desktop_path.exists() {
            let _ = fs::remove_file(&desktop_path);
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn listen_for_toggle(app: tauri::AppHandle) -> std::io::Result<()> {
    use std::io::Read;
    use std::os::unix::net::UnixListener;

    let listener = UnixListener::bind(socket_path())?;
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buffer = [0; 32];
            if let Ok(n) = stream.read(&mut buffer) {
                if &buffer[..n] == b"toggle" {
                    toggle_window(&app);
                }
            }
        }
    });
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn socket_path() -> PathBuf {
    let home = std::env::var_os("HOME").expect("Could not find HOME directory");
    PathBuf::from(home).join(".local/share/r-clipboard/daemon.sock")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(any(windows, target_os = "macos"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _| {
        if !args.iter().any(|arg| arg == "--daemon") {
            toggle_window(app);
        }
    }));

    builder
        .setup(|app| {
            let app_handle = app.handle().clone();
            #[cfg(target_os = "linux")]
            listen_for_toggle(app_handle.clone())?;

            let dir = app.path().app_local_data_dir().ok();
            let entry = keyring::Entry::new(&app.config().identifier, "history-key").ok();
            let store = History::open(dir.as_deref(), entry.as_ref())?;
            app.manage(Mutex::new(store));

            #[cfg(any(windows, target_os = "macos"))]
            if !std::env::args().any(|arg| arg == "--daemon") {
                toggle_window(&app_handle);
            }

            // Monitor focus loss to hide
            if let Some(window) = app_handle.get_webview_window("main") {
                let window_clone = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::Focused(focused) = event {
                        if !*focused {
                            let _ = window_clone.hide();
                        }
                    }
                });
            }

            // Clipboard monitor
            thread::spawn(move || monitor_clipboard(app_handle));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_history,
            is_history_persistent,
            delete_item,
            toggle_pin,
            clear_all,
            select_item,
            select_emoji,
            get_image_base64,
            get_autostart_status,
            toggle_autostart
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    #[cfg(target_os = "linux")]
    let _ = fs::remove_file(socket_path());
}
