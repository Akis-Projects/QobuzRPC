# qobuz-rpc

Shows what you're playing in the Qobuz desktop app on your Discord profile.

Made for DreiFxn, that's why it's windows only, otherwise it wouldn't exist.

It reads the current track from the Windows media controls, or from the Qobuz window title and its player state file if Qobuz isn't listed there, so there's nothing to set up on the Qobuz side. The window has a switch for Rich Presence and one each for thumbnail, title, artist, album and progress. Closing the window hides it in the tray, and the tray icon has Show and Quit. Start with Windows adds it to your login items and starts it straight into the tray. Whatever Qobuz doesn't hand over (cover, album, track length) is looked up on Deezer using the artist and title.

## Setup

Create an application in the [Discord developer portal](https://discord.com/developers/applications). The name you give it is what Discord shows after "Listening to". Copy its Application ID and paste it into the field at the bottom of the window.

## Building

You need Rust 1.95 or newer and the MSVC toolchain.

```sh
cargo build --release
```

The exe ends up at `target\release\qobuz-rpc.exe`. Settings are saved to `%APPDATA%\qobuz-rpc\config.json`.

## License

GPL-3.0-only, see `LICENSE`.

## Credits

Icons are from [Lucide](https://lucide.dev) (ISC) and the font is [Inter](https://rsms.me/inter) (SIL OFL 1.1).
