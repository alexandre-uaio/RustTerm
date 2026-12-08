# Publica uma nova versao do RustTerm no GitHub (https://github.com/alexandre-uaio/RustTerm)
#
#   powershell -ExecutionPolicy Bypass -File publicar.ps1
#   (ou clique duas vezes em "Publicar no GitHub.cmd")
#
# O que ele faz:
# 1. Le a versao em Cargo.toml (agora 1.0.1) e confere se o instalador tem a mesma.
# 2. Salva (commit) as alteracoes que ainda nao foram salvas.
# 3. Cria o repositorio no GitHub, se ainda nao existir.
# 4. Envia o codigo (git push) e a etiqueta da versao (vX.Y.Z).
# 5. Ao receber a etiqueta, o GitHub Actions compila e publica o Release com:
#      Windows  RustTerm-Setup-windows-x64.exe e RustTerm-portable-windows-x64.zip
#      Linux    RustTerm-linux-amd64.deb (Ubuntu, Debian e derivados) e RustTerm-linux-x86_64.tar.gz
#      macOS    RustTerm-macos.dmg
#    Leva uns 15 minutos. O texto do Release vem de packaging\release-notes.md.
# 6. Com o GitHub CLI ("gh") instalado, ja publica na hora os arquivos do Windows
#    feitos neste computador e liga o GitHub Pages (pasta docs).
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$owner = "alexandre-uaio"
$repo = "RustTerm"
function Get-CrateVersion($file) {
    (Select-String -Path $file -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
}
$version = Get-CrateVersion "Cargo.toml"
$setupVersion = Get-CrateVersion "installer\Cargo.toml"
if ($version -ne $setupVersion) { throw "Versoes diferentes: Cargo.toml tem $version e installer\Cargo.toml tem $setupVersion." }
if (-not (Select-String -Path "packaging\release-notes.md" -Pattern ([regex]::Escape($version)) -Quiet)) {
    Write-Host "Aviso: packaging\release-notes.md nao menciona a versao $version." -ForegroundColor Yellow
}
$tag = "v$version"
$hasGh = [bool](Get-Command gh -ErrorAction SilentlyContinue)
Write-Host "RustTerm $version -> https://github.com/$owner/$repo" -ForegroundColor Cyan

# 1. Salvar alteracoes pendentes
$pending = git status --porcelain
if ($pending) {
    Write-Host "Salvando as alteracoes pendentes..."
    git add -A
    git commit -m "RustTerm $version"
    if ($LASTEXITCODE -ne 0) { throw "Nao foi possivel salvar as alteracoes (git commit)." }
}

# 2. Repositorio
git ls-remote origin 2>$null | Out-Null
if ($LASTEXITCODE -ne 0) {
    if ($hasGh) {
        gh repo create "$owner/$repo" --public --description "Terminal, SSH, SFTP e tuneis em uma so janela - feito em Rust" --homepage "https://www.uaio.com.br"
    } else {
        Write-Host "O repositorio ainda nao existe no GitHub." -ForegroundColor Yellow
        Write-Host "Vou abrir a pagina de criacao: use o nome '$repo', deixe-o PUBLICO e NAO marque 'Add a README'."
        Start-Process "https://github.com/new?name=$repo&visibility=public"
        Read-Host "Depois de clicar em 'Create repository', aperte Enter aqui"
    }
}

# 3. A versao ja foi publicada?
$remoteTag = git ls-remote --tags origin "refs/tags/$tag"
if ($remoteTag) {
    throw "A versao $tag ja existe no GitHub. Aumente a versao em Cargo.toml e installer\Cargo.toml antes de publicar."
}

# 4. Codigo
git push -u origin main
if ($LASTEXITCODE -ne 0) { throw "Nao foi possivel enviar o codigo (git push)." }

# 5. Etiqueta da versao -> o GitHub Actions compila Windows, Linux (.deb e .tar.gz) e macOS e publica o Release
git rev-parse -q --verify "refs/tags/$tag" | Out-Null
if ($LASTEXITCODE -ne 0) { git tag -a $tag -m "RustTerm $version" }
git push origin $tag
if ($LASTEXITCODE -ne 0) { throw "Nao foi possivel enviar a etiqueta $tag." }

# 6. Extras com o GitHub CLI
if ($hasGh) {
    $setup = "dist\RustTerm-Setup-windows-x64.exe"
    $built = (Test-Path $setup) -and ((Get-Item $setup).VersionInfo.ProductVersion -like "$version*")
    if (-not $built) {
        powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1
    }
    $files = $setup, "dist\RustTerm-portable-windows-x64.zip", "dist\SHA256SUMS-windows.txt"
    gh release view $tag -R "$owner/$repo" 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) {
        gh release upload $tag @files --clobber -R "$owner/$repo"
    } else {
        gh release create $tag @files --verify-tag --title "RustTerm $version" --notes-file packaging\release-notes.md -R "$owner/$repo"
    }
    gh api -X POST "repos/$owner/$repo/pages" -f "source[branch]=main" -f "source[path]=/docs" 2>$null | Out-Null
}

Write-Host ""
Write-Host "Pronto! RustTerm $version enviado." -ForegroundColor Green
Write-Host "  Andamento:  https://github.com/$owner/$repo/actions   (uns 15 minutos)"
Write-Host "  Versao:     https://github.com/$owner/$repo/releases/tag/$tag"
Write-Host "  Arquivos que vao aparecer:"
Write-Host "    Windows   RustTerm-Setup-windows-x64.exe, RustTerm-portable-windows-x64.zip"
Write-Host "    Linux     RustTerm-linux-amd64.deb, RustTerm-linux-x86_64.tar.gz"
Write-Host "    macOS     RustTerm-macos.dmg"
if (-not $hasGh) {
    Write-Host "  Pagina:     se ainda nao ligou, em Settings > Pages escolha 'main' e a pasta '/docs' para publicar https://$owner.github.io/$repo/"
} else {
    Write-Host "  Pagina:     https://$owner.github.io/$repo/"
}
