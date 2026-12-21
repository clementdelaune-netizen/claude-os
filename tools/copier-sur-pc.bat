@echo off
rem Copie Claude OS sur le disque interne (demande les droits administrateur)
net session >nul 2>&1
if errorlevel 1 (
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0copier-sur-pc.ps1"
echo.
pause
