Lucvia releases
===============

Download the Windows x64 ZIP from [Lucvia Releases](https://github.com/xmorvay/Lucvia/releases)
and extract it into a new folder outside the source checkout. The archive contains `target/release/lucvia.exe`,
compiled replacement shaders in `target/shader-replace/`, and the AMD launcher
and configuration files. It does not include any game files or vendor runtimes.

Installation
------------

1. From the [DirectX 12 Agility SDK 1.620.2 package](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2), copy `build/native/bin/x64/D3D12Core.dll` to `target/release/D3D12/`.
2. For the AMD launcher, obtain the matching x64 `amd_fidelityfx_loader_dx12.dll` and `amd_fidelityfx_upscaler_dx12.dll` from the [AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK). Place both in `target/release/fsr/`.
3. In PowerShell, run the AMD Series S preset with your own supported game directory:

   ```powershell
   .\play-amd.bat "D:\Games\GameFolder"
   ```

Use `target/release/lucvia.exe run --help` to see the available profiles and
launch options. The AMD preset is not a recommendation for NVIDIA systems.
For plain game activity, use **User Settings > Registered Games** in the Discord desktop app and add the running `lucvia.exe`. This does not send a Rich Presence card.

Keyboard and mouse
------------------

The supplied `controls.ini` uses WASD on a Turkish Q keyboard. On foot, left
click attacks and right click aims or focuses. When the player is confirmed
unarmed, left click sends melee (X) instead of fire (RT), even without focus.
When armed or when the weapon state is unknown, left click keeps its fire
binding. Set `lmb_melee = 0` to keep that binding while unarmed too.

While focused and unarmed, F punches (X) and R guards (A, the same button as
Enter). Outside that context, F is the vehicle key and R sends no pad button.
B still sends contextual X. Change `focused_punch` and `focused_guard` to
rebind the focused actions. The game selects the animation.

Updating
--------

Keep the old folder until the new build starts. To retain saves and settings
from the AMD launcher, copy `local/data/` to the new folder. You can also copy
`local/cache/`; Lucvia rebuilds entries when the shader or pipeline cache key
changes. Always use the compiled replacement shaders from the same ZIP as the
executable.

Verify the ZIP with `Get-FileHash -Algorithm SHA256` and compare the result
with the checksum on the release page. The release tag identifies the source
used to build the package.
