@echo off
rem Demarrer Claude OS sans la cle (demande les droits administrateur)
net session >nul 2>&1
if errorlevel 1 (
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0demarrer-sans-cle.ps1"
echo.
pause
