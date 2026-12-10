@echo off
cd /d "%~dp0"
if exist "src-tauri\target\release\anemone.exe" (
  start "" "src-tauri\target\release\anemone.exe"
) else (
  npm run tauri dev
)
