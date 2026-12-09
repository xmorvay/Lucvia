Lucvia setup
============

Build on Windows with the Microsoft C++ build tools and a Windows SDK with DXC:

```powershell
cargo build --locked --release -p larp
```

Lucvia does not include game files, subtitle data, or vendor runtimes. For a
portable install outside the source checkout, copy `target/release/lucvia.exe`
to `bin/`, `target/shader-replace/` to `bin/shader-replace/`, and `controls.ini`
to the install root. Keep the executable and compiled shaders from the same
build. Put the matching x64 D3D12 Agility SDK runtime in `bin/D3D12/` if the
installed Windows runtime does not provide the SDK version the executable requests.

Run from the install root in PowerShell, using your own supported executable:

```powershell
.\bin\lucvia.exe run 'D:\Games\GameFolder\game_scarlett_master.exe' --execute --console series-s
```

Use `run --help` for command options. Keep the game's files, saves, caches, and
logs outside the source checkout.

Turkish controls and subtitles
------------------------------

The supplied `controls.ini` uses Turkish Q bindings. See
[controls and input](controls-and-input.md) for the key map. Set `LARP_LANGUAGE`
to `tr` for available Turkish text. For the optional Turkish dialogue subtitles,
set `LARP_NATIVE_SUBTITLES` to your local subtitle folder before launch. Lucvia
loads the text on supported title builds; it does not include Turkish voice audio.

Graphics and frame generation
-----------------------------

Use `F10` for graphics settings. For NVIDIA DLSS, place your compatible x64
`nvngx_dlss.dll` in `bin/dlss/`. For DLSS Frame Generation, also provide
`nvngx_dlssg.dll` there and use a supported GPU and driver. In `F10`, select
DLSS as the frame generator and set frame generation to `2x`. A missing or
unsupported runtime can leave the game presenting without generated frames.
Generated frames do not increase the game's rendering rate.

Other frame generation backends have their own runtime requirements. See
[environment variables](environment-variables.md#display-hdr-upscaling--frame-generation).

Updates
-------

Keep the old install until the new build starts. Reuse the same external data
folder or back it up before switching. Do not overwrite `controls.ini` if you
want to preserve your own bindings. For Discord Rich Presence, the existing
`LUCVIA_DISCORD_APP_ID` setting is unchanged.
