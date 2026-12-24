# r-clipboard

Download an installer from [GitHub Releases](https://github.com/rogier-stegeman/r-clipboard/releases). You need access to this private repository. You can install the app without Git, Rust or Node.js. Older releases may only have Windows installers.

| Platform | Download | Installation |
| --- | --- | --- |
| Windows x64 | `-setup.exe` or `.msi` | Run one installer. |
| Debian or Ubuntu x64 | `.deb` | Run `sudo apt install ./r-clipboard_*.deb` from the directory containing the downloaded package. |
| Other Linux x64 | `.AppImage` | Mark the file executable and run it. Install `xdotool` for automatic paste on X11. On Wayland, paste manually after selecting an item. |
| macOS, Apple silicon or Intel | Universal `.dmg` | Open the image and drag r-clipboard to Applications. Automatic paste requires Accessibility permission. |

The macOS build has no Apple Developer ID signature or notarization. Gatekeeper may block it.

## Update notifications

When you open the popup, r-clipboard checks GitHub Releases for a newer stable version at most once every 24 hours. Dismiss the notice to skip that version. Open **Settings** (Ctrl+4) to turn off daily checks, select **Check now** or open **Releases** in your browser. You choose when to download and install an update.

While the repository is private, update checks need the GitHub CLI (`gh`) on the app’s PATH. Run `gh auth login` with an account that can read the repository. You can also use **Releases** with a signed-in browser without installing the CLI. Update checks never send clipboard contents.

## Clipboard storage

The app stores text and PNG images together in `history.sqlite3` in Tauri’s local app data directory. On Linux this defaults to `~/.local/share/org.rclipboard.desktop/`. Older `history.json` files and loose PNGs remain unencrypted and are neither imported nor deleted.

SQLCipher encrypts the database with a random 256-bit key. The Rust backend stores that key in Linux Secret Service, macOS Keychain or Windows Credential Manager under the app identifier and `history-key`. Losing the key makes the saved history unrecoverable.

If the keyring or encrypted database is unavailable at startup, the app displays a warning and keeps new history in memory until exit. Unlock the keyring and restart the app to retry. Pins are temporary in this mode too.

The build bundles SQLCipher and OpenSSL. Building OpenSSL requires Perl, a C compiler and a make tool. On Linux, install the D-Bus development headers and run a Secret Service provider for persistent history.

## Keyboard shortcut

Open Settings (Ctrl+4), type a shortcut such as `Super+V` or `Ctrl+Shift+V` and select Save. Use Ctrl, Alt or Super (Cmd on macOS) with a letter or digit. Shift is optional.

Linux defaults to Super+V. Windows and macOS retain Ctrl+Shift+V and Cmd+Shift+V respectively. If the desktop already uses the combination, free it in system settings or choose another.

On GNOME, an existing custom shortcut running this executable with `--toggle` is reused. Saving changes updates that launcher, so it still works when the app is closed. Otherwise the app must be running. Wayland without a GNOME launcher uses the desktop shortcut portal, where the desktop controls the final binding.

## Running from source

Install the native build prerequisites for Tauri and SQLCipher, then run `npm ci` in the repository root. On Windows use a Visual Studio developer shell with native Perl available.

| Command | What it does |
| --- | --- |
| `npm run dev` | Stop the running app and launch Tauri development mode. Press Ctrl+C to exit. |
| `npm test` | Run the Rust tests. |
| `npm run build` | Compile the release executable in `src-tauri/target/release`. Windows stops the app first to unlock the executable. |
| `npm start` / `npm stop` / `npm restart` | Manage the local release in the background. |
| `npm run deploy` | Build and restart from the current checkout, including local changes. |
| `npm run update` | Fast-forward the current branch from its upstream, run `npm ci`, then deploy. |

For a feature branch, run `npm ci` and `npm run dev` in its checkout. After exiting, run `npm start` from your main checkout to resume the previous release. Checkouts share clipboard history and settings. Stop targets r-clipboard processes for your user on Linux and macOS or your session on Windows, including copies started from other checkouts or an installer.

Use `npm run update` from a clean checkout. It updates the local executable only. Packaged installations are updated separately through their installers.

## Testing and releasing installers

Pull requests targeting `main` run JavaScript syntax checks and Rust tests on Linux. Ordinary branch pushes without a PR trigger no builds.

To try installers before a release, open **Actions → Build desktop installers → Run workflow**, select a branch and check any combination of Linux, Windows and macOS. Leave all boxes unchecked to run only the Linux checks. Download the packages from **Artifacts** on the run page within three days.

For example, to build only Windows and Linux from a pushed branch, run

```bash
gh workflow run build-windows.yml --ref my-branch -f windows=true -f linux=true
```

Pushing a `v*` tag runs tests and builds installers on all three platforms. The release job publishes the installers only after all three builds succeed. Manual runs never publish a release.
