// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
fn forward_to_daemon() -> bool {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    let socket_path = r_clipboard_lib::socket_path();
    let _ = std::fs::create_dir_all(socket_path.parent().unwrap());
    if socket_path.exists() {
        match UnixStream::connect(&socket_path) {
            Ok(mut stream) => {
                let toggle = std::env::args().any(|arg| arg == "--toggle" || arg == "-t");
                let cmd = if toggle { "toggle" } else { "show" };
                let _ = stream.write_all(cmd.as_bytes());
                return true;
            }
            Err(err) if err.kind() == std::io::ErrorKind::ConnectionRefused => {
                let _ = std::fs::remove_file(&socket_path);
            }
            Err(_) => {}
        }
    }
    false
}

fn main() {
    #[cfg(target_os = "linux")]
    if forward_to_daemon() {
        return;
    }
    r_clipboard_lib::run();
}
