# Como gerar o RustTerm para Windows, Linux e macOS

O RustTerm é um único código que funciona nos três sistemas. Cada versão
precisa ser compilada **no próprio sistema** (um Mac para o macOS, um Linux
para o Linux). Há duas formas de fazer isso.

---

## Opção 1 — Automática, pelo GitHub (recomendada, não precisa de Mac nem de Linux)

O projeto já vem com uma receita pronta (`.github/workflows/build.yml`) que usa
os computadores gratuitos do GitHub para gerar as três versões de uma vez.

1. Crie uma conta em <https://github.com> (se ainda não tiver).
2. Crie um repositório novo (pode ser **privado**), por exemplo `rustterm`.
3. Envie para ele o conteúdo desta pasta (`app`). Pelo terminal, dentro da pasta:
   ```
   git init
   git add .
   git commit -m "RustTerm"
   git branch -M main
   git remote add origin https://github.com/SEU-USUARIO/rustterm.git
   git push -u origin main
   ```
   (Ou use o GitHub Desktop: "Add existing repository" → escolha a pasta `app` → "Publish".)
4. No site do repositório, abra a aba **Actions**. A compilação começa sozinha
   e leva uns 10–15 minutos.
5. Ao terminar, abra a execução e baixe, em **Artifacts**:
   - `RustTerm-windows` → `RustTerm-Setup-windows-x64.exe` (instalador) e `RustTerm-portable-windows-x64.zip`
   - `RustTerm-linux` → `RustTerm-linux-amd64.deb` (Ubuntu, Debian e derivados) e `RustTerm-linux-x86_64.tar.gz`
   - `RustTerm-macos` → `RustTerm-macos.dmg` (funciona em Macs Intel e Apple Silicon)

**Para publicar uma versão oficial:** mude a versão em `Cargo.toml` e
`installer/Cargo.toml`, atualize `CHANGELOG.md` e `packaging/release-notes.md`
e rode `publicar.ps1` (ou clique duas vezes em **Publicar no GitHub**). O script
cria a *tag* `vX.Y.Z`, e todos os arquivos aparecem sozinhos na página
**Releases** do repositório.

---

## Opção 2 — Manual, em cada computador

### Linux (Ubuntu, Debian, Mint…)
1. Instale o Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
2. Na pasta do projeto: `bash packaging/build-linux.sh`
   (o script instala as bibliotecas necessárias e pede sua senha uma vez)
3. O resultado fica em `dist/RustTerm-linux-x86_64.tar.gz`. Para instalar:
   descompacte e rode `./install.sh` — o RustTerm aparece no menu de aplicativos.
4. **Pacote .deb** (Ubuntu, Debian, Mint, Pop!_OS…): `bash packaging/build-deb.sh`.
   - O pacote fica em `dist/RustTerm-linux-amd64.deb`.
   - Para instalar: `sudo apt install ./dist/RustTerm-linux-amd64.deb`.
   - Ele coloca o programa em `/usr/bin/rustterm`, com ícone, atalho no menu e descrição para a loja de programas.
   - Um `.deb` compilado no Ubuntu 22.04 funciona do 22.04 em diante e no Debian 12+.

Em outras distribuições (Fedora, Arch…), instale antes os pacotes equivalentes
a `libxkbcommon-dev`, `libgl1-mesa-dev`, `libxcb*-dev` e `libwayland-dev` e rode
`SKIP_DEPS=1 bash packaging/build-linux.sh`.

### macOS
1. Instale as ferramentas da Apple: `xcode-select --install`
2. Instale o Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Na pasta do projeto: `bash packaging/build-macos.sh`
4. O resultado fica em `dist/RustTerm-macos.dmg` (com o `RustTerm.app` dentro).

> O app não é assinado com um certificado de desenvolvedor Apple. Na primeira
> vez, clique com o botão direito em **RustTerm.app → Abrir** e confirme.
> Para distribuir sem esse aviso é preciso uma conta Apple Developer (paga) para
> assinar e "notarizar" o app.

### Windows
Na pasta do projeto:
`powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1`
O resultado fica em `dist\`: o instalador `RustTerm-Setup-windows-x64.exe` e a versão portátil `RustTerm-portable-windows-x64.zip`.

---

## Diferenças entre os sistemas

| | Windows | Linux | macOS |
|---|---|---|---|
| Terminal local | PowerShell, PowerShell 7, Prompt de Comando, WSL, Git Bash | o shell do usuário (bash, zsh…) | o shell do usuário (zsh) |
| SSH no terminal | OpenSSH do Windows | `ssh` do sistema | `ssh` do sistema |
| Navegador de arquivos (SFTP), túneis, MultiExec, macros, idioma | ✔ | ✔ | ✔ |
| Configurações salvas em | `%APPDATA%\RustTerm` | `~/.config/RustTerm` | `~/Library/Application Support/RustTerm` |
