// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let toggle_arg = args.contains(&"--toggle".to_string()) || args.contains(&"-t".to_string());

    let home = std::env::var("HOME").expect("Could not find HOME directory");
    let data_dir = PathBuf::from(home).join(".local/share/r-clipboard");
    let _ = std::fs::create_dir_all(&data_dir);

    let socket_path = data_dir.join("daemon.sock");
    if socket_path.exists() {
        match UnixStream::connect(&socket_path) {
            Ok(mut stream) => {
                let cmd = if toggle_arg { "toggle" } else { "show" };
                let _ = stream.write_all(cmd.as_bytes());
                return; // Exit second instance immediately
            }
            Err(_) => {
                // If connecting failed, the socket file is orphaned. Remove it.
                let _ = std::fs::remove_file(&socket_path);
            }
        }
    }

    // Start the first instance (daemon)
    r_clipboard_lib::run();
}
