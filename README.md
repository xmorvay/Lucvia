# Lucvia

Lucvia is a Windows compatibility-layer fork of [LARP](https://github.com/larpcity/larp).

Build from the repository root with `build.bat`. The output is `target/release/lucvia.exe`. Install the matching D3D12 and AMD FidelityFX runtime files next to it, then run `play-amd.bat "D:\Games\GameFolder"` with your own supported game directory.

- **Quit:** F10 → Display → Menu → Quit game. Confirm twice. In the classic menu, Quit game is on the Picture tab.
- **Input:** With `LARP_CONTROLS=auto`, controller activity temporarily takes priority and mouse and keyboard return when the controller goes idle. In automatic prompt mode, newly loaded game prompts follow the latest input. A screen that has already loaded its icons may need to be reopened. Use F10 → Controls → Mouse and keyboard to enable or disable it live.
- **Right stick:** Hold **Alt** and move the mouse for relative analog input, or hold **Mouse5** and drag to place the stick. **I/J/K/L** move it using the keyboard. The default `R` key stays bound to the Xbox **X** button.
- **Discord Rich Presence:** Set `LUCVIA_DISCORD_APP_ID` to the public Application ID of your Discord application and run Lucvia while the Discord desktop app is running. Presence uses local Discord IPC and displays the application name, a play status and elapsed time.

## Documentation

- [Configuration and launch switches](docs/environment-variables.md)
- [Controls and input](docs/controls-and-input.md)
- [Upstream source and release notes](https://github.com/larpcity/larp/releases)

Lucvia keeps the upstream `LARP_*` environment variable names for launcher compatibility. The [GPL license](LICENSE) and original notices apply to the inherited code.
