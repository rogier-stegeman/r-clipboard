# Tauri + Vanilla

This template should help get you started developing with Tauri in vanilla HTML, CSS and Javascript.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Clipboard storage

The app stores text and PNG images together in `history.sqlite3` in Tauri’s local app data directory. On Linux this defaults to `~/.local/share/org.rclipboard.desktop/`. Older `history.json` files and loose PNGs remain unencrypted and are neither imported nor deleted.

SQLCipher encrypts the database with a random 256-bit key. The Rust backend stores that key in Linux Secret Service, macOS Keychain or Windows Credential Manager under the app identifier and `history-key`. Losing the key makes the saved history unrecoverable.

If the keyring or encrypted database is unavailable at startup, the app displays a warning and keeps new history in memory until exit. Unlock the keyring and restart the app to retry. Pins are temporary in this mode too.

The build bundles SQLCipher and OpenSSL. Building OpenSSL requires Perl, a C compiler and a make tool. On Linux, install the D-Bus development headers and run a Secret Service provider for persistent history.
