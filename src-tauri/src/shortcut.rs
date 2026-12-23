use std::fs;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{
    Builder, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

#[cfg(target_os = "linux")]
use gio::prelude::*;

#[cfg(target_os = "linux")]
const DEFAULT: &str = "Super+V";
#[cfg(target_os = "windows")]
const DEFAULT: &str = "Ctrl+Shift+V";
#[cfg(target_os = "macos")]
const DEFAULT: &str = "Cmd+Shift+V";

#[derive(Default)]
pub struct Binding(pub Mutex<Option<String>>);

fn parse(value: &str) -> Result<Shortcut, String> {
    let invalid = "Use Ctrl, Alt or Super with a letter or digit.";
    let key = value.rsplit('+').next().unwrap_or("");
    if !value.split('+').all(|part| {
        matches!(part, "Ctrl" | "Control" | "Alt" | "Super" | "Cmd" | "Shift") || part == key
    }) {
        return Err(invalid.into());
    }
    let shortcut: Shortcut = value.parse().map_err(|_| invalid)?;
    if key.len() != 1
        || !key.as_bytes()[0].is_ascii_alphanumeric()
        || !shortcut
            .mods
            .intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
    {
        return Err(invalid.into());
    }
    Ok(shortcut)
}

// Reuse a launcher for this executable so GNOME can also start a stopped app.
#[cfg(target_os = "linux")]
pub fn launcher() -> Option<gio::Settings> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
    if !desktop.split(':').any(|name| name == "GNOME") {
        return None;
    }
    let schema = "org.gnome.settings-daemon.plugins.media-keys";
    let custom = format!("{schema}.custom-keybinding");
    let source = gio::SettingsSchemaSource::default()?;
    source.lookup(schema, true)?;
    source.lookup(&custom, true)?;
    let exe = std::env::current_exe().ok()?;
    gio::Settings::new(schema)
        .strv("custom-keybindings")
        .iter()
        .find_map(|path| {
            let settings = gio::Settings::with_path(&custom, path);
            let command = settings.string("command");
            let program = command.strip_suffix(" --toggle")?;
            (std::path::Path::new(program.trim_matches('"')) == exe).then_some(settings)
        })
}

#[cfg(target_os = "linux")]
pub fn launcher_label(settings: &gio::Settings) -> Option<String> {
    let value = settings.string("binding");
    if value.is_empty() {
        return None;
    }
    let mut parts: Vec<_> = value
        .split('>')
        .map(|s| s.trim_start_matches('<'))
        .collect();
    let key = parts.pop()?.to_uppercase();
    Some(format!("{}+{key}", parts.join("+")))
}

pub fn register(app: &AppHandle) -> Result<(), String> {
    app.manage(Binding::default());
    #[cfg(target_os = "linux")]
    if launcher().is_some() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    if super::wayland() {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(err) = super::wayland_shortcut(&handle).await {
                eprintln!("Desktop shortcut unavailable: {err}");
            }
        });
        return Ok(());
    }

    let plugin = Builder::new()
        .with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed {
                super::toggle_window(app);
            }
        })
        .build();
    app.plugin(plugin).map_err(|e| e.to_string())?;
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    let value = fs::read_to_string(dir.join("shortcut")).unwrap_or_else(|_| DEFAULT.into());
    app.global_shortcut()
        .register(parse(&value)?)
        .map_err(|e| e.to_string())?;
    *app.state::<Binding>().0.lock().unwrap() = Some(value);
    Ok(())
}

#[cfg(target_os = "linux")]
fn accelerator(value: &str) -> String {
    let (mods, key) = value.rsplit_once('+').unwrap();
    let mut binding = String::new();
    for modifier in mods.split('+') {
        binding.push_str(match modifier {
            "Control" | "Ctrl" => "<Control>",
            "Alt" => "<Alt>",
            "Shift" => "<Shift>",
            _ => "<Super>",
        });
    }
    binding + &key.to_ascii_lowercase()
}

pub fn save(app: &AppHandle, value: String) -> Result<(), String> {
    let new = parse(&value)?;
    #[cfg(target_os = "linux")]
    if let Some(settings) = launcher() {
        return settings
            .set_string("binding", &accelerator(&value))
            .map_err(|e| e.to_string());
    }
    if super::wayland() {
        return Err("Change this shortcut in desktop settings.".into());
    }
    let state = app.state::<Binding>();
    let mut current = state.0.lock().unwrap();
    let old = current.as_deref().map(parse).transpose()?;
    if old == Some(new) {
        return Ok(());
    }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let manager = app
        .try_state::<tauri_plugin_global_shortcut::GlobalShortcut<tauri::Wry>>()
        .ok_or("Global shortcuts unavailable")?;
    manager.register(new).map_err(|e| e.to_string())?;
    let result = (|| {
        if let Some(previous) = old {
            manager.unregister(previous).map_err(|e| e.to_string())?;
        }
        if let Err(err) = fs::write(dir.join("shortcut"), &value) {
            if let Some(previous) = old {
                let _ = manager.register(previous);
            }
            return Err(err.to_string());
        }
        *current = Some(value);
        Ok(())
    })();
    if result.is_err() {
        let _ = manager.unregister(new);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_shortcuts() {
        assert!(parse(DEFAULT).is_ok());
        assert!(parse("Super+V").is_ok());
        assert!(parse("Ctrl+Shift+9").is_ok());
        for invalid in ["V", "Shift+A", "Super+", "Ctrl+F1", "Ctrl+V+B"] {
            assert!(parse(invalid).is_err());
        }
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn gnome_bindings() {
        assert_eq!(accelerator("Super+V"), "<Super>v");
        assert_eq!(accelerator("Ctrl+Shift+C"), "<Control><Shift>c");
    }
}
