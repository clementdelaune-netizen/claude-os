@echo off
rem Verifie (et repare) la cle Claude OS
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0verifier-cle.ps1"
echo.
pause
