@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0src" || exit /b 1
set "CARGO_TARGET_DIR=%CD%\target"
cargo +1.98.1 build --locked --release -p larp
set "code=%errorlevel%"
popd
exit /b %code%
