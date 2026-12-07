@echo off
setlocal EnableExtensions DisableDelayedExpansion
set "root=%~dp0"
set "bin=%root%src\target\release"
if not exist "%bin%\larp.exe" (echo run build.bat first 1>&2 & exit /b 1)
if not exist "%bin%\D3D12\D3D12Core.dll" (echo missing D3D12 runtime - see README.md 1>&2 & exit /b 1)
for %%D in (loader upscaler) do if not exist "%bin%\fsr\amd_fidelityfx_%%D_dx12.dll" (echo missing FidelityFX runtime - see README.md 1>&2 & exit /b 1)
if "%~1"=="" (echo usage: play-amd.bat "game directory" 1>&2 & exit /b 1)
if not exist "%~f1\game_scarlett_master.exe" (echo game executable not found 1>&2 & exit /b 1)
for /f "tokens=1 delims==" %%V in ('set LARP_ 2^>nul') do set "%%V="
set "LARP_CACHE_DIR=%root%local\cache"
set "LARP_DATA_DIR=%root%local\data"
set "LARP_FSR_PATH=%bin%\fsr"
set "LARP_NATIVE_SUBTITLES=%root%subtitles\native"
set "LARP_CONTROLS_INI=%root%controls.ini"
set "LARP_CONTROLS=mnk"
set "LARP_PROMPTS=keys"
set "LARP_MOUSE_CAMERA=direct"
set "LARP_FRAME_RATE=60"
set "LARP_DISPLAY_MODE=borderless"
set "LARP_FIXED_WINDOW_TITLE=1"
set "LARP_NO_MODS=1"
set "LARP_PIPELINE_WAIT_MS=0"
set "LARP_KEEP_DRAWN_PIPELINES=1"
set "LARP_SHADER_REPLACE=%root%src\target\shader-replace"
set "LARP_SKIP_PIPELINES=7c90a988167650a1"
if not exist "%LARP_DATA_DIR%\7952987A\" mkdir "%LARP_DATA_DIR%\7952987A" || exit /b 1
if not exist "%LARP_DATA_DIR%\7952987A\settings.ini" copy /b "%root%settings-amd.ini" "%LARP_DATA_DIR%\7952987A\settings.ini" >nul || exit /b 1
"%bin%\larp.exe" run "%~f1\game_scarlett_master.exe" --execute --console series-s
exit /b %errorlevel%
