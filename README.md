Lucvia
======

Lucvia is an x86-64 Windows compatibility layer for supported Xbox Series titles.
It is based on LARP and adds live input switching, an in-game quit option, and
optional Discord Rich Presence. No game files are included.

Quick Start
-----------

* Download the Windows x64 package from [Releases](https://github.com/xmorvay/Lucvia/releases).
* See [Installation and updates](docs/releases.md) for the required runtimes and launch command.
* Build from source: run `build.bat` with the Microsoft C++ build tools and Windows SDK with DXC installed. The Rust toolchain is pinned in [rust-toolchain.toml](rust-toolchain.toml).
* Run the tests: `cargo test --locked --workspace`.
* Report a bug: open a [GitHub issue](https://github.com/xmorvay/Lucvia/issues) with the build, GPU driver, and logs from `lucvia.exe zip-logs`.

Essential Documentation
-----------------------

* [Configuration and launch switches](docs/environment-variables.md). Lucvia retains the `LARP_*` names for launcher compatibility.
* [Controls and input](docs/controls-and-input.md). With `LARP_CONTROLS=auto`, newly loaded prompts follow the active input. Reopen a screen if it has already loaded its icons.
* To exit from the game, open **F10 > Display > Menu > Quit game** and confirm twice. In the classic menu, use the **Picture** tab.
* [License](LICENSE). Lucvia is distributed under GPL-3.0-or-later.

Discord Rich Presence
---------------------

Create an application named **Lucvia** in the [Discord Developer Portal](https://discord.com/developers/applications).
Set `LUCVIA_DISCORD_APP_ID` to its public Application ID before launching Lucvia.
For the Lucvia artwork, export the [1024 × 1024 mark](docs/lucvia-discord.svg) to
PNG, upload it as a Rich Presence asset named `lucvia`, and set
`LUCVIA_DISCORD_ASSET=lucvia` before launching.

With the Discord desktop app open and activity sharing enabled, the card shows
**Playing with Lucvia**, the active Series S or Series X profile, and elapsed time.
Leave the Application ID unset to disable presence. No Discord token is needed.

Development
===========

* Launcher and CLI: [apps/larp](apps/larp)
* Shader translation: [crates/larp-shader](crates/larp-shader)
* D3D12 pipelines and caching: [crates/larp-gpu](crates/larp-gpu)
* [Replacement shaders](shaders/replace/README.md)
* [Contribution guidelines](CONTRIBUTING.md)

Acknowledgements
================

Thanks to [larpcity/larp](https://github.com/larpcity/larp) and [xcl-dev/xcl](https://github.com/xcl-dev/xcl).
