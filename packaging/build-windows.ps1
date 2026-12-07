# Builds the Windows release of RustTerm:
#   dist\RustTerm-Setup-windows-x64.exe   installer (per-user, no admin rights)
#   dist\RustTerm-portable-windows-x64.zip  portable copy (settings kept next to the program)
# Run from the project folder:  powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Build of RustTerm failed" }
# The installer carries the program built above inside itself.
cargo build --release -p rustterm-setup
if ($LASTEXITCODE -ne 0) { throw "Build of the installer failed" }

New-Item -ItemType Directory -Force "dist" | Out-Null
Copy-Item -Force "target\release\rustterm-setup.exe" "dist\RustTerm-Setup-windows-x64.exe"

$out = "dist\RustTerm-portable"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "target\release\rustterm.exe" "$out\RustTerm.exe"
if (Test-Path "LICENSE") { Copy-Item "LICENSE" "$out\LICENSE.txt" }
# An existing rustterm.json next to the program switches on portable mode.
[IO.File]::WriteAllText((Join-Path (Resolve-Path $out) "rustterm.json"), "{}")
$readme = @"
RustTerm - versao portatil

Abra RustTerm.exe. Nao precisa instalar.
Suas sessoes e configuracoes ficam no arquivo rustterm.json, nesta mesma pasta,
entao voce pode levar a pasta inteira num pendrive.

https://github.com/alexandre-uaio/RustTerm  -  www.uaio.com.br
"@
[IO.File]::WriteAllText((Join-Path (Resolve-Path $out) "LEIA-ME.txt"), $readme)

$zip = "dist\RustTerm-portable-windows-x64.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path "$out\*" -DestinationPath $zip

Get-FileHash -Algorithm SHA256 "dist\RustTerm-Setup-windows-x64.exe", $zip |
    ForEach-Object { "{0}  {1}" -f $_.Hash.ToLower(), (Split-Path $_.Path -Leaf) } |
    Set-Content -Encoding ascii "dist\SHA256SUMS-windows.txt"

Write-Host "Done:"
Get-ChildItem dist -File | ForEach-Object { Write-Host ("  {0}  ({1:N1} MB)" -f $_.Name, ($_.Length / 1MB)) }
