# Publica o RustTerm no GitHub (https://github.com/alexandre-uaio/RustTerm)
#
#   powershell -ExecutionPolicy Bypass -File publicar.ps1
#
# 1. Cria o repositorio no GitHub, se ainda nao existir (com o GitHub CLI "gh";
#    sem ele, abre a pagina de criacao no navegador).
# 2. Envia o codigo (git push).
# 3. Cria a etiqueta da versao (v1.0.0). Ao receber a etiqueta, o GitHub Actions
#    compila Windows, Linux e macOS e publica tudo em "Releases" sozinho
#    (leva uns 15 minutos).
# 4. Com o "gh" instalado, ja publica na hora o instalador do Windows feito aqui
#    e liga o GitHub Pages (pasta docs).
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

$owner = "alexandre-uaio"
$repo = "RustTerm"
$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$tag = "v$version"
$hasGh = [bool](Get-Command gh -ErrorAction SilentlyContinue)
Write-Host "RustTerm $version -> https://github.com/$owner/$repo" -ForegroundColor Cyan

# 1. Repositorio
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

# 2. Codigo
git push -u origin main
if ($LASTEXITCODE -ne 0) { throw "Nao foi possivel enviar o codigo (git push)." }

# 3. Etiqueta da versao -> o GitHub Actions publica o Release
git rev-parse -q --verify "refs/tags/$tag" | Out-Null
if ($LASTEXITCODE -ne 0) { git tag -a $tag -m "RustTerm $version" }
git push origin $tag
if ($LASTEXITCODE -ne 0) { throw "Nao foi possivel enviar a etiqueta $tag." }

# 4. Extras com o GitHub CLI
if ($hasGh) {
    if (-not (Test-Path "dist\RustTerm-Setup-windows-x64.exe")) {
        powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1
    }
    $files = "dist\RustTerm-Setup-windows-x64.exe", "dist\RustTerm-portable-windows-x64.zip", "dist\SHA256SUMS-windows.txt"
    gh release view $tag -R "$owner/$repo" 2>$null | Out-Null
    if ($LASTEXITCODE -eq 0) {
        gh release upload $tag @files --clobber -R "$owner/$repo"
    } else {
        gh release create $tag @files --verify-tag --title "RustTerm $version" --notes-file packaging\release-notes.md -R "$owner/$repo"
    }
    gh api -X POST "repos/$owner/$repo/pages" -f "source[branch]=main" -f "source[path]=/docs" 2>$null | Out-Null
}

Write-Host ""
Write-Host "Pronto!" -ForegroundColor Green
Write-Host "  Codigo:   https://github.com/$owner/$repo"
Write-Host "  Versoes:  https://github.com/$owner/$repo/releases  (os arquivos aparecem quando o Actions terminar)"
Write-Host "  Andamento: https://github.com/$owner/$repo/actions"
if (-not $hasGh) {
    Write-Host "  Pagina:   em Settings > Pages, escolha 'main' e a pasta '/docs' para publicar https://$owner.github.io/$repo/"
} else {
    Write-Host "  Pagina:   https://$owner.github.io/$repo/  (alguns minutos para aparecer)"
}
