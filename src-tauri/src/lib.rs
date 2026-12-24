mod desktop;
mod history;
#[cfg(target_os = "linux")]
mod popup;
mod updates;

use history::{History, HistorySnapshot};
#[cfg(target_os = "linux")]
use std::path::PathBuf;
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

    for &byte in bytes.iter().take(1000) {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
    }
    if bytes.len() > 1000 {
        for &byte in &bytes[bytes.len() - 1000..] {
            hash = hash.wrapping_mul(33).wrapping_add(byte as u64);
        }
    }
    hash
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
            notify_history_changed(&app_handle);
        } else {
            eprintln!("Could not save clipboard item");
        }
    }
}

fn notify_history_changed(app: &tauri::AppHandle) {
    for window in app.webview_windows().values() {
        if window.is_visible().unwrap_or(false) {
            let _ = window.emit_to(window.label(), "history-updated", ());
        }
    }
}

// Commands

#[tauri::command]
fn get_history(
    window: tauri::WebviewWindow,
    revision: Option<u64>,
) -> Result<Option<HistorySnapshot>, String> {
    // The popup may have closed while its refresh was queued.
    if !window.is_visible().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    history(window.app_handle())?
        .items_since(revision)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn is_history_persistent(app: tauri::AppHandle) -> Result<bool, String> {
    Ok(history(&app)?.persistent)
}

#[tauri::command]
fn delete_item(id: i64, app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.delete(id).map_err(|e| e.to_string())?;
    notify_history_changed(&app);
    Ok(())
}

#[tauri::command]
fn toggle_pin(id: i64, app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.toggle_pin(id).map_err(|e| e.to_string())?;
    notify_history_changed(&app);
    Ok(())
}

#[tauri::command]
fn clear_all(app: tauri::AppHandle) -> Result<(), String> {
    history(&app)?.clear_unpinned().map_err(|e| e.to_string())?;
    notify_history_changed(&app);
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

    desktop::paste_selection(&app)
}

#[tauri::command]
fn select_emoji(text: String, app: tauri::AppHandle) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(text).map_err(|e| e.to_string())?;

    desktop::paste_selection(&app)
}

fn thumbnail(png: Vec<u8>) -> Result<Vec<u8>, String> {
    // The expanded preview is 80 CSS pixels at up to 2x resolution.
    const SIZE: u32 = 160;
    let (width, height, bytes) = read_png_to_rgba(&png).ok_or("Invalid clipboard image")?;
    if width <= SIZE && height <= SIZE {
        return Ok(png);
    }
    let image = image::RgbaImage::from_raw(width, height, bytes).ok_or("Invalid RGBA data")?;
    let preview = image::DynamicImage::ImageRgba8(image).thumbnail(SIZE, SIZE);
    encode_png(preview.width(), preview.height(), preview.as_bytes())
}

#[tauri::command]
async fn get_image_thumbnail(id: i64, app: tauri::AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use base64::Engine;
        let png = history(&app)?.image(id).map_err(|e| e.to_string())?;
        let b64 = base64::prelude::BASE64_STANDARD.encode(thumbnail(png)?);
        Ok(format!("data:image/png;base64,{b64}"))
    })
    .await
    .map_err(|e| e.to_string())?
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
                    desktop::toggle_window(&app);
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
            desktop::toggle_window(app);
        }
    }));

    let mut context = tauri::generate_context!();
    // Transparent windows require private macOS APIs. Use a standard background there.
    if cfg!(target_os = "macos") {
        for window in &mut context.config_mut().app.windows {
            window.transparent = false;
        }
    }

    let app = builder
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--daemon")
                .build(),
        )
        .on_window_event(|window, event| {
            if window.label() == "main" || window.label().starts_with("popup-") {
                if let tauri::WindowEvent::Focused(focused) = event {
                    if let Some(popup) = window.get_webview_window(window.label()) {
                        desktop::focus_changed(popup, *focused);
                    }
                }
            }
        })
        .setup(|app| {
            let app_handle = app.handle().clone();
            #[cfg(target_os = "linux")]
            {
                if let Some(window) = app.get_webview_window("main") {
                    popup::setup(&window.gtk_window()?);
                }
                listen_for_toggle(app_handle.clone())?;
            }

            let dir = app.path().app_local_data_dir().ok();
            let entry = keyring::Entry::new(&app.config().identifier, "history-key").ok();
            let store = History::open(dir.as_deref(), entry.as_ref())?;
            app.manage(Mutex::new(store));

            #[cfg(windows)]
            desktop::setup_popups(&app_handle);

            if let Err(err) = desktop::register_shortcut(&app_handle) {
                eprintln!("Desktop shortcut unavailable: {err}");
            }
            if !std::env::args().any(|arg| arg == "--daemon") {
                desktop::toggle_window(&app_handle);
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
            get_image_thumbnail,
            updates::check_for_updates,
            updates::open_releases,
            desktop::hide_popup,
            desktop::desktop_status,
            desktop::set_shortcut,
            desktop::get_autostart_status,
            desktop::toggle_autostart
        ])
        .build(context)
        .expect("error while building tauri application");

    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } = _event
        {
            desktop::toggle_window(_app);
        }
    });

    #[cfg(target_os = "linux")]
    let _ = std::fs::remove_file(socket_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_preview_preserves_aspect_ratio_and_transparency_without_upscaling() {
        let rgba = [10, 20, 30, 128];
        let original = encode_png(640, 360, &rgba.repeat(640 * 360)).unwrap();
        let preview = thumbnail(original).unwrap();
        let (width, height, pixels) = read_png_to_rgba(&preview).unwrap();
        assert_eq!((width, height), (160, 90));
        assert_eq!(&pixels[..4], &rgba);

        let small = encode_png(1, 1, &rgba).unwrap();
        assert_eq!(thumbnail(small.clone()).unwrap(), small);
    }
}
