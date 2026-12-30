@echo off
rem Double-click this file to start the Mesh Viewer setup wizard on Windows. Options are passed on to install.ps1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
set code=%errorlevel%
if "%~1"=="" pause
exit /b %code%
