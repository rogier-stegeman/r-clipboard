use tauri::{Manager, Emitter};
use serde::{Serialize, Deserialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime};
use std::os::unix::net::UnixListener;
use std::io::Read;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ClipItem {
    pub id: String,
    #[serde(rename = "type")]
    pub item_type: String, // "text" or "image"
    pub content: Option<String>,
    pub image_path: Option<String>,
    pub timestamp: u64,
    pub pinned: bool,
    pub width: Option<usize>,
    pub height: Option<usize>,
}

fn get_data_dir() -> PathBuf {
    let home = std::env::var("HOME").expect("Could not find HOME directory");
    PathBuf::from(home).join(".local/share/r-clipboard")
}

fn load_history(data_dir: &Path) -> Vec<ClipItem> {
    let history_file = data_dir.join("history.json");
    if !history_file.exists() {
        return Vec::new();
    }
    let data = match fs::read_to_string(&history_file) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

fn save_history(data_dir: &Path, history: &[ClipItem]) {
    let history_file = data_dir.join("history.json");
    if let Ok(data) = serde_json::to_string_pretty(history) {
        let _ = fs::write(&history_file, data);
    }
}

fn prune_and_save_history(data_dir: &Path, history: Vec<ClipItem>) {
    let mut pinned: Vec<ClipItem> = history.iter().filter(|item| item.pinned).cloned().collect();
    let mut unpinned: Vec<ClipItem> = history.iter().filter(|item| !item.pinned).cloned().collect();

    // Sort both by timestamp desc to make sure newest is first
    pinned.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    unpinned.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    let max_unpinned = if pinned.len() >= 100 { 0 } else { 100 - pinned.len() };
    if unpinned.len() > max_unpinned {
        for item in &unpinned[max_unpinned..] {
            if item.item_type == "image" {
                if let Some(ref path) = item.image_path {
                    let _ = fs::remove_file(path);
                }
            }
        }
        unpinned.truncate(max_unpinned);
    }

    let mut combined = pinned;
    combined.extend(unpinned);

    save_history(data_dir, &combined);
}

fn save_text_to_history(data_dir: &Path, text: String) {
    let mut history = load_history(data_dir);
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    let mut existing_pinned = false;
    let mut existing_id = None;
    for item in &history {
        if item.item_type == "text" && item.content.as_ref() == Some(&text) {
            existing_pinned = item.pinned;
            existing_id = Some(item.id.clone());
            break;
        }
    }

    if let Some(id) = existing_id {
        history.retain(|item| item.id != id);
    }

    let new_item = ClipItem {
        id: format!("txt_{}", timestamp),
        item_type: "text".to_string(),
        content: Some(text),
        image_path: None,
        timestamp,
        pinned: existing_pinned,
        width: None,
        height: None,
    };

    history.insert(0, new_item);
    prune_and_save_history(data_dir, history);
}

fn save_image_to_history(data_dir: &Path, image: arboard::ImageData) {
    let images_dir = data_dir.join("images");
    let _ = fs::create_dir_all(&images_dir);

    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    let id = format!("img_{}", timestamp);
    let filename = format!("{}.png", id);
    let image_path = images_dir.join(filename);

    if let Ok(png_data) = encode_png(image.width as u32, image.height as u32, &image.bytes) {
        if fs::write(&image_path, png_data).is_ok() {
            let mut history = load_history(data_dir);
            let new_item = ClipItem {
                id,
                item_type: "image".to_string(),
                content: None,
                image_path: Some(image_path.to_string_lossy().to_string()),
                timestamp,
                pinned: false,
                width: Some(image.width),
                height: Some(image.height),
            };

            history.insert(0, new_item);
            prune_and_save_history(data_dir, history);
        }
    }
}

fn encode_png(width: u32, height: u32, rgba_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut vec = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut vec, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(rgba_bytes).map_err(|e| e.to_string())?;
    }
    Ok(vec)
}

fn read_png_to_rgba(path: &str) -> Option<(u32, u32, Vec<u8>)> {
    let file = fs::File::open(path).ok()?;
    let decoder = png::Decoder::new(file);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    Some((info.width, info.height, bytes.to_vec()))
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
                        tauri::PhysicalPosition::new(win_x, win_y)
                    ));
                }
            }
            let _ = window.show();
            // Use xdotool to force focus on X11 — Tauri's set_focus() is a polite
            // request that GNOME's focus-stealing prevention often ignores.
            let app_for_focus = app_handle.clone();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(80));
                // Force X11 focus by window title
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
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(80));
        let _ = Command::new("xdotool")
            .args(&["key", "--clearmodifiers", "ctrl+v"])
            .output();
    });
}

fn monitor_clipboard(app_handle: tauri::AppHandle, data_dir: PathBuf) {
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

        if let Ok(text) = clipboard.get_text() {
            if !text.is_empty() && text != last_text {
                last_text = text.clone();
                save_text_to_history(&data_dir, text);
                let _ = app_handle.emit("history-updated", ());
            }
        } else if let Ok(image) = clipboard.get_image() {
            let hash = simple_hash(&image.bytes);
            if hash != last_image_hash {
                last_image_hash = hash;
                save_image_to_history(&data_dir, image);
                let _ = app_handle.emit("history-updated", ());
            }
        }
    }
}

// Commands

#[tauri::command]
fn get_history() -> Result<Vec<ClipItem>, String> {
    let data_dir = get_data_dir();
    Ok(load_history(&data_dir))
}

#[tauri::command]
fn delete_item(id: String, app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = get_data_dir();
    let mut history = load_history(&data_dir);
    if let Some(item) = history.iter().find(|item| item.id == id) {
        if item.item_type == "image" {
            if let Some(ref path) = item.image_path {
                let _ = fs::remove_file(path);
            }
        }
    }
    history.retain(|item| item.id != id);
    save_history(&data_dir, &history);
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn toggle_pin(id: String, app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = get_data_dir();
    let mut history = load_history(&data_dir);
    if let Some(item) = history.iter_mut().find(|item| item.id == id) {
        item.pinned = !item.pinned;
    }
    prune_and_save_history(&data_dir, history);
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn clear_all(app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = get_data_dir();
    let mut history = load_history(&data_dir);
    for item in &history {
        if !item.pinned && item.item_type == "image" {
            if let Some(ref path) = item.image_path {
                let _ = fs::remove_file(path);
            }
        }
    }
    history.retain(|item| item.pinned);
    save_history(&data_dir, &history);
    let _ = app.emit("history-updated", ());
    Ok(())
}

#[tauri::command]
fn select_item(id: String, app: tauri::AppHandle) -> Result<(), String> {
    let data_dir = get_data_dir();
    let history = load_history(&data_dir);

    if let Some(item) = history.iter().find(|item| item.id == id) {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;

        if item.item_type == "text" {
            if let Some(ref content) = item.content {
                clipboard.set_text(content.clone()).map_err(|e| e.to_string())?;
            }
        } else if item.item_type == "image" {
            if let Some(ref path) = item.image_path {
                if let Some((w, h, rgba)) = read_png_to_rgba(path) {
                    let img_data = arboard::ImageData {
                        width: w as usize,
                        height: h as usize,
                        bytes: std::borrow::Cow::Owned(rgba),
                    };
                    clipboard.set_image(img_data).map_err(|e| e.to_string())?;
                }
            }
        }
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
fn get_image_base64(id: String) -> Result<String, String> {
    let data_dir = get_data_dir();
    let image_path = data_dir.join("images").join(format!("{}.png", id));

    if !image_path.exists() {
        return Err("Image not found".to_string());
    }

    let bytes = fs::read(&image_path).map_err(|e| e.to_string())?;
    use base64::Engine;
    let b64 = base64::prelude::BASE64_STANDARD.encode(&bytes);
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let data_dir = get_data_dir();
    let _ = fs::create_dir_all(&data_dir);

    tauri::Builder::default()
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let socket_path = data_dir.join("daemon.sock");

            // Unix domain socket server
            let listener = UnixListener::bind(&socket_path)
                .expect("Failed to bind Unix socket");

            let app_handle_clone = app_handle.clone();
            thread::spawn(move || {
                for stream in listener.incoming() {
                    match stream {
                        Ok(mut stream) => {
                            let mut buffer = [0; 32];
                            if let Ok(bytes_read) = stream.read(&mut buffer) {
                                let msg = String::from_utf8_lossy(&buffer[..bytes_read]);
                                if msg == "toggle" {
                                    toggle_window(&app_handle_clone);
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }
            });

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
            let app_handle_clone2 = app_handle.clone();
            let data_dir_clone = data_dir.clone();
            thread::spawn(move || {
                monitor_clipboard(app_handle_clone2, data_dir_clone);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_history,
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

    // Cleanup socket on exit
    let home = std::env::var("HOME").ok();
    if let Some(h) = home {
        let socket_path = PathBuf::from(h).join(".local/share/r-clipboard/daemon.sock");
        let _ = fs::remove_file(socket_path);
    }
}
