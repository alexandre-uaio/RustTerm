<p align="center">
  <img src="packaging/rustterm.png" width="96" alt="RustTerm">
</p>

<h1 align="center">RustTerm</h1>

<p align="center">
  Terminais, SSH, transferência de arquivos (SFTP) e túneis em uma só janela.<br>
  Rápido, leve e feito em Rust.
</p>

<p align="center">
  <a href="https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-Setup-windows-x64.exe"><b>⬇ Baixar para Windows (instalador)</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-portable-windows-x64.zip">Versão portátil (.zip)</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-linux-amd64.deb"><b>⬇ Ubuntu / Debian (.deb)</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-macos.dmg">macOS (.dmg)</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/alexandre-uaio/RustTerm/releases">Todas as versões</a>
  &nbsp;·&nbsp;
  <a href="docs/MANUAL.md">Manual</a>
</p>

![Tela inicial do RustTerm](docs/images/inicio.png)

## O que ele faz

- **Abas de terminal**: Windows PowerShell, PowerShell 7, Prompt de comando, WSL e Git Bash, lado a lado com as sessões remotas.
- **Sessões SSH salvas** e organizadas em pastas, com usuário, porta, chave privada, compressão e *keep-alive*. Há também **Conexão rápida** (`usuário@host:porta`) na barra de cima.
- **Arquivos remotos (SFTP)**: um painel lateral mostra os arquivos do servidor da aba aberta. Você pode enviar arrastando arquivos para a janela, baixar, renomear, apagar, criar pastas e editar arquivos de texto direto no servidor (Ctrl+S salva).
- **Túneis SSH**: redirecionamento local, remoto e dinâmico (proxy SOCKS), com início automático opcional.
- **Dividir a tela** em 2 ou 4 terminais e **MultiExec** para digitar em todos ao mesmo tempo.
- **Ferramentas**: verificador de portas abertas, ping, gerador de chaves SSH e **macros** (textos e comandos prontos para enviar com um clique).
- **Temas de cores** (Midnight, Solarized, Ocean e Paper), modo claro e escuro, e tamanho de fonte ajustável.
- **Português do Brasil e inglês**, com troca pelo menu *Configurações › Idioma*.
- **Exportar e importar sessões**: leve suas sessões, túneis e macros para outro computador em um arquivo (menu *Sessões*).
- **Modo portátil**: leve a pasta num pendrive com as sessões junto.
- **Windows, Linux e macOS**: instalador para Windows, pacote `.deb` para Ubuntu/Debian e `.dmg` para Mac.

![Terminal aberto no RustTerm](docs/images/terminal.png)

## Instalação no Windows

1. Baixe o **[instalador](https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-Setup-windows-x64.exe)** e abra-o.
2. Clique em **Instalar**. Não precisa de permissão de administrador: o programa é instalado só para o seu usuário.
3. O RustTerm aparece no menu Iniciar (e na área de trabalho, se você quiser).

Para remover, vá em **Configurações do Windows › Aplicativos**, procure **RustTerm** e clique em **Desinstalar**.

> **Aviso do Windows SmartScreen:** como o programa ainda não tem assinatura digital paga, o Windows pode mostrar “O Windows protegeu o computador”. Clique em **Mais informações › Executar assim mesmo**.

### Versão portátil

Baixe o **[.zip portátil](https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-portable-windows-x64.zip)**, extraia em qualquer pasta (ou pendrive) e abra `RustTerm.exe`. As sessões e configurações ficam no arquivo `rustterm.json`, na mesma pasta.

### Requisitos

- Windows 10 (versão 1809 ou mais nova) ou Windows 11, 64 bits.
- As sessões SSH usam o cliente OpenSSH que já vem com o Windows. Se ele não estiver instalado, ative-o em *Configurações › Aplicativos › Recursos opcionais › Cliente OpenSSH*.

## Instalação no Linux (Ubuntu, Debian, Mint e derivados)

1. Baixe o **[pacote .deb](https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-linux-amd64.deb)**.
2. Clique duas vezes nele e escolha **Instalar**. Também dá pelo terminal:
   ```bash
   sudo apt install ./RustTerm-linux-amd64.deb
   ```
3. O RustTerm aparece no menu de aplicativos. Para remover: `sudo apt remove rustterm`.

Funciona no Ubuntu 22.04 ou mais novo, no Debian 12 ou mais novo e nos derivados: Linux Mint 21+, Pop!_OS, Zorin, elementary OS e outros.

Em outras distribuições, use o **[.tar.gz](https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-linux-x86_64.tar.gz)**: extraia e rode `./install.sh`.

## Instalação no macOS

Baixe o **[.dmg](https://github.com/alexandre-uaio/RustTerm/releases/latest/download/RustTerm-macos.dmg)** e arraste o RustTerm para *Aplicativos*. Funciona em Macs Intel e Apple Silicon.

Na primeira vez, clique com o botão direito em **RustTerm › Abrir**, porque o app não tem assinatura paga da Apple.

Para compilar você mesmo em qualquer sistema, veja **[COMPILAR.md](COMPILAR.md)**.

## Compilar a partir do código

Você precisa do [Rust](https://rustup.rs) instalado.

```powershell
cargo run --release                                                  # abre o programa
powershell -ExecutionPolicy Bypass -File packaging\build-windows.ps1  # gera o instalador e o .zip em dist\
```

No Linux: `bash packaging/build-deb.sh` gera o pacote `.deb` em `dist/`.

## Documentação

- [Manual do usuário](docs/MANUAL.md)
- [Como compilar para Windows, Linux e macOS](COMPILAR.md)
- [Novidades de cada versão](CHANGELOG.md)

## Licença

Software livre sob a [licença MIT](LICENSE).

## Autor

Desenvolvido por **Alexandre Souza**

- Site: [www.uaio.com.br](https://www.uaio.com.br)
- Instagram: [@alexandre.souza.eng](https://www.instagram.com/alexandre.souza.eng)
- E-mail: [alexandre@uaio.com.br](mailto:alexandre@uaio.com.br)
