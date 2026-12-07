@echo off
rem Clique duas vezes para publicar o RustTerm no GitHub (codigo + versao).
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0publicar.ps1"
echo.
pause
