@echo off
rem Pose le correctif de Claude OS (demande les droits administrateur)
net session >nul 2>&1
if errorlevel 1 (
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0installer-correctif.ps1"
echo.
pause
