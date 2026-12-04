@echo off
cd /d "%~dp0"
echo Membuka web compiler Rust...
start "" "http://localhost:7878/"
node server.js
pause
