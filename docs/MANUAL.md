# Manual do RustTerm

Versão 1.0.1 · [Página do projeto](https://github.com/alexandre-uaio/RustTerm) · [www.uaio.com.br](https://www.uaio.com.br)

O RustTerm reúne numa janela só os terminais do seu computador, as conexões SSH com servidores, a troca de arquivos com eles (SFTP) e os túneis SSH.

---

## Sumário

1. [Instalar e remover](#1-instalar-e-remover)
2. [Conhecendo a janela](#2-conhecendo-a-janela)
3. [Terminais locais](#3-terminais-locais)
4. [Sessões SSH](#4-sessões-ssh)
5. [Arquivos remotos (SFTP)](#5-arquivos-remotos-sftp)
6. [Dividir a tela e MultiExec](#6-dividir-a-tela-e-multiexec)
7. [Túneis SSH](#7-túneis-ssh)
8. [Ferramentas](#8-ferramentas)
9. [Macros](#9-macros)
10. [Preferências e idioma](#10-preferências-e-idioma)
11. [Atalhos de teclado](#11-atalhos-de-teclado)
12. [Onde ficam suas configurações](#12-onde-ficam-suas-configurações)
13. [Abrir pela linha de comando](#13-abrir-pela-linha-de-comando)
14. [Problemas comuns](#14-problemas-comuns)

---

## 1. Instalar e remover

![Instalador](images/instalador.png)

**Instalador:** baixe `RustTerm-Setup-windows-x64.exe` na [página de versões](https://github.com/alexandre-uaio/RustTerm/releases/latest), abra-o e clique em **Instalar**.

- O programa é instalado só para o seu usuário, em `%LOCALAPPDATA%\Programs\RustTerm`, e não pede permissão de administrador.
- O instalador cria um atalho no menu Iniciar e, se você quiser, outro na área de trabalho.
- Para atualizar, rode o instalador de uma versão mais nova. Suas sessões são mantidas.
- Para remover, use **Configurações do Windows › Aplicativos › RustTerm › Desinstalar**. Na remoção você pode escolher se apaga também as sessões salvas.

**Versão portátil:** baixe `RustTerm-portable-windows-x64.zip` e extraia onde quiser.

- Tudo fica dentro da pasta extraída, inclusive o arquivo `rustterm.json` com as sessões.
- Enquanto o modo portátil estiver ativo, a barra de status mostra **Modo portátil**.

**Instalação silenciosa (para administradores de TI):**

```
RustTerm-Setup-windows-x64.exe --silent [--dir "C:\Pasta"] [--no-desktop]
"%LOCALAPPDATA%\Programs\RustTerm\uninstall.exe" --uninstall --silent
```

> Se o Windows SmartScreen avisar “O Windows protegeu o computador”, clique em **Mais informações › Executar assim mesmo**. O aviso aparece porque o programa ainda não tem assinatura digital paga.

**Linux: Ubuntu, Debian, Linux Mint, Pop!_OS, Zorin e outros derivados**

- Baixe `RustTerm-linux-amd64.deb` e clique duas vezes nele para abrir a loja de programas, depois em **Instalar**.
- Também dá pelo terminal:
  ```bash
  sudo apt install ./RustTerm-linux-amd64.deb
  ```
- O RustTerm aparece no menu de aplicativos.
- Para atualizar, instale o `.deb` da versão nova por cima. Para remover: `sudo apt remove rustterm`.
- Funciona no Ubuntu 22.04+, no Debian 12+ e nos derivados (computadores de 64 bits, Intel/AMD).
- O terminal local usa o seu shell de sempre (bash, zsh…), e o SSH usa o `ssh` do sistema (pacote `openssh-client`, já instalado na maioria das distribuições).

**Outras distribuições Linux:** baixe `RustTerm-linux-x86_64.tar.gz`, extraia e rode `./install.sh`. O programa é instalado só para o seu usuário.

**macOS (Intel e Apple Silicon):**

- Abra o `RustTerm-macos.dmg` e arraste o **RustTerm** para **Aplicativos**.
- Na primeira vez, clique com o botão direito em **RustTerm › Abrir** e confirme.

## 2. Conhecendo a janela

![Tela inicial](images/inicio.png)

| Área | Para que serve |
|---|---|
| **Barra de ferramentas** (topo) | Sessão, Terminal, Dividir, MultiExec, Túneis, Portas, Chaves, Configurações, Ajuda e Sobre |
| **Conexão rápida** (topo, à direita) | Digite `usuário@host` ou `usuário@host:porta` e clique em **Conectar** |
| **Barra lateral** (esquerda) | Quatro painéis: Sessões, Arquivos remotos, Ferramentas e Macros |
| **Abas** | Cada terminal ou conexão abre numa aba. A aba **Início** traz atalhos e as sessões recentes. Para dar um nome à aba, clique duas vezes nela ou use o botão direito › **Renomear aba…**. Deixe o nome vazio para voltar ao automático |
| **Barra de status** (rodapé) | Tipo da aba atual, tamanho do terminal (colunas × linhas), túneis ativos e hora |

## 3. Terminais locais

- Clique em **Terminal** na barra de ferramentas, ou use **Ctrl+Shift+T**, para abrir o terminal padrão.
- Para escolher outro terminal, use o menu **Terminal**: Windows PowerShell, PowerShell 7, Prompt de comando, WSL (Linux) ou Git Bash.
- Para selecionar texto, arraste o mouse. O texto é copiado automaticamente. **Ctrl+C** com algo selecionado também copia; sem seleção, interrompe o comando.
- Para colar, use o **botão direito**, **Ctrl+V** ou **Shift+Insert**.
- A rodinha do mouse volta no histórico. O número de linhas guardadas se ajusta em Preferências.

![Terminal](images/terminal.png)

## 4. Sessões SSH

**Criar uma sessão:** clique em **Sessão** (ou **Ctrl+Shift+N**) e preencha os campos:

- **Nome**: como a sessão aparece na lista.
- **Pasta**: agrupa as sessões, por exemplo “Produção” ou “Casa”.
- **Host**, **Porta** e **Usuário**: endereço do servidor e dados de acesso.
- **Chave privada** (opcional): o arquivo da sua chave SSH. Sem ela, o servidor pede a senha no próprio terminal.
- **Manter a conexão ativa**: evita que a conexão caia quando fica parada.
- **Comprimir o tráfego**: útil em conexões lentas.
- **Opções extras**: para quem conhece as opções do OpenSSH.

**Usar a lista de sessões:**

- Clique duas vezes numa sessão para conectar.
- O botão direito abre Editar, Duplicar e Excluir.
- O campo **Filtrar sessões** procura pelo nome ou endereço.

Além de SSH, uma sessão também pode ser um **terminal local** (com pasta inicial) ou um **programa** qualquer que rode num terminal.

> As conexões SSH no terminal usam o cliente OpenSSH do Windows. Se ele faltar, ative em *Configurações › Aplicativos › Recursos opcionais › Cliente OpenSSH*.

## 5. Arquivos remotos (SFTP)

Com uma aba SSH aberta, clique no ícone de **pasta** na barra lateral. O painel mostra os arquivos do servidor.

**Navegar**
- Clique duas vezes numa pasta para entrar.
- Use os botões do topo para ir à **Pasta acima**, à **Pasta inicial** ou **Atualizar** a lista.

**Enviar arquivos**
- Arraste arquivos do Windows Explorer para a janela do RustTerm, ou use **Enviar arquivos para cá**.

**Com o botão direito num arquivo**
- **Abrir**, **Editar**, **Baixar…**, **Renomear** e **Excluir**.

**Pastas**
- **Nova pasta** cria uma pasta no servidor.

**Editar direto no servidor**
- **Editar** abre arquivos de texto numa aba de editor.
- **Ctrl+S** grava no servidor.

O painel de arquivos faz o próprio login, usando a mesma chave ou senha da sessão. Ele aceita os métodos de criptografia modernos usados pelos servidores atuais.

## 6. Dividir a tela e MultiExec

- **Dividir** mostra vários terminais ao mesmo tempo: *Um terminal*, *Dois lado a lado*, *Dois empilhados* ou *Quatro em grade*. Clique num deles para digitar.
- **MultiExec** (**Ctrl+Shift+M**) envia o que você digita para **todos** os terminais abertos. É ótimo para rodar o mesmo comando em vários servidores. Enquanto está ligado, o botão fica destacado.

## 7. Túneis SSH

Clique em **Túneis** para criar e controlar redirecionamentos de porta.

| Tipo | Exemplo de uso |
|---|---|
| **Local** | Acessar no seu computador (ex.: `localhost:5433`) um banco que só existe dentro do servidor (ex.: `localhost:5432` lá) |
| **Remoto** | Deixar o servidor acessar um serviço que roda no seu computador |
| **Dinâmico (proxy SOCKS)** | Navegar pela rede do servidor configurando o navegador para usar `localhost:1080` |

- Cada túnel pode **Iniciar quando o aplicativo abrir**.
- Os túneis ativos aparecem na barra de status.
- Para ver as mensagens de um túnel, abra o console dele.

## 8. Ferramentas

No painel **Ferramentas** da barra lateral:

- **Verificador de portas** (**Portas** na barra de cima): descobre quais portas estão abertas num host e mostra o serviço comum de cada uma (SSH, HTTP etc.).
- **Ping em um host**: faz ping no endereço digitado na Conexão rápida.
- **Gerar uma chave SSH** (**Chaves** na barra de cima): abre o gerador de chaves do OpenSSH.
- **Abrir minha pasta .ssh** e **Abrir pasta de configurações**.

## 9. Macros

Macros são textos ou comandos que você usa sempre.

1. No painel **Macros**, clique em **Nova**, dê um nome e escreva o texto. Uma quebra de linha no fim funciona como Enter.
2. Clique no macro para enviá-lo ao terminal atual, ou a todos os terminais se o MultiExec estiver ligado.

## 10. Preferências e idioma

Abra **Configurações** na barra de ferramentas:

- **Idioma**: Português (Brasil) ou English. Também dá para trocar pelo menu *Configurações › Idioma*.
- **Tema da janela**: escuro ou claro.
- **Cores do terminal**: Midnight, Classic (cores fortes, estilo terminal clássico), Solarized, Ocean ou Paper.
- **Tamanho do texto** e **Terminal padrão**.
- **Fonte do terminal**: *Automática* usa a fonte do sistema (Consolas no Windows, Menlo no Mac, DejaVu Sans Mono no Linux). Também dá para escolher Hack, Cascadia Mono e outras instaladas.
- **Espaço entre linhas**: em 100%, os banners e desenhos feitos com caracteres (como as telas de boas-vindas de servidores) ficam contínuos. Aumente se preferir mais espaço entre as linhas.
- **Manter o texto legível sobre fundos coloridos**: quando um programa pinta o fundo, como o `ls` faz com algumas pastas em verde, e a cor do texto fica difícil de ler, o texto aparece em preto ou branco.
- **Linhas de histórico** guardadas por terminal.
- **Copiar o texto assim que for selecionado** e **Colar com o botão direito**.
- **Perguntar antes de fechar um terminal em execução**.
- No fim da janela aparece **onde ficam suas sessões e configurações**, com os botões **Abrir pasta**, **Exportar…** e **Importar…** (veja a [seção 12](#12-onde-ficam-suas-configurações)).

## 11. Atalhos de teclado

| Atalho | Ação |
|---|---|
| Ctrl+Shift+T | Novo terminal local |
| Ctrl+Shift+N | Nova sessão |
| Ctrl+Shift+W | Fechar aba |
| Ctrl+Shift+← / → | Aba anterior / próxima |
| Ctrl+Shift+M | Liga/desliga o MultiExec |
| Ctrl+C (com seleção) | Copiar (sem seleção, interrompe) |
| Ctrl+V, Shift+Insert, botão direito | Colar |
| Ctrl+S (no editor) | Salvar o arquivo remoto |

## 12. Onde ficam suas configurações

| Situação | Arquivo |
|---|---|
| Instalado (Windows) | `%APPDATA%\RustTerm\config.json` |
| Portátil | `rustterm.json`, na mesma pasta do `RustTerm.exe` |
| Linux | `~/.config/RustTerm/config.json` |
| macOS | `~/Library/Application Support/RustTerm/config.json` |
| Personalizado | Defina a variável de ambiente `RUSTTERM_CONFIG` com o caminho do arquivo |

O caminho exato aparece no fim da janela **Configurações**, com um botão para abrir a pasta.

**Levar as sessões para outro computador:**

1. No computador antigo, use **Sessões › Exportar sessões…** e salve o arquivo, por exemplo num pendrive ou na nuvem.
2. No computador novo, use **Sessões › Importar sessões…** e escolha esse arquivo.
   - As sessões, os túneis e os macros são somados aos que já existem; os repetidos são ignorados.
   - As suas preferências do computador novo não mudam.
3. As senhas salvas só vão junto se você marcar **Incluir as senhas salvas** ao exportar.
4. Se as sessões usam chave SSH, copie também a pasta `.ssh` (fica em `C:\Users\<você>\.ssh`). O próprio RustTerm avisa quando falta uma chave.

Para fazer backup, use a exportação ou copie o arquivo acima.

> **Atenção:** senhas salvas em sessões ficam nesse arquivo sem criptografia. Prefira chaves SSH.

## 13. Abrir pela linha de comando

```
RustTerm.exe --local                 abre direto um terminal local
RustTerm.exe --session "Servidor web" abre uma sessão salva (pode repetir)
RustTerm.exe --version               mostra a versão
```

No Linux e no macOS o comando é `rustterm`, com as mesmas opções.

**Modo de demonstração** (para gravar vídeos e tirar fotos do programa):

| Opção | O que faz |
|---|---|
| `--split columns`, `rows` ou `grid` | Começa com 2 ou 4 terminais na tela |
| `--multiexec` | Começa com o MultiExec ligado |
| `--show about`, `settings`, `tunnels`, `help`, `scanner` ou `export` | Abre essa janela ao iniciar |
| `--side sessions`, `files`, `tools`, `macros` ou `hidden` | Escolhe o painel lateral, ou esconde o painel |
| `--type-file comandos.txt` | Digita cada linha do arquivo no terminal, como uma pessoa, e aperta Enter |
| `--screenshot foto.png` e `--shot-delay 10` | Tira uma foto da janela, esperando 10 segundos antes, e fecha |
| `--record pasta --seconds 20 --fps 15` | Grava a janela como uma sequência de imagens |
| `--size 820x1060` | Tamanho da janela |

Nesse modo nada é salvo nas suas configurações. Para usar sessões de exemplo em vez das suas, aponte `RUSTTERM_CONFIG` para outro arquivo.

## 14. Problemas comuns

**“ssh não é reconhecido” ou a sessão SSH fecha na hora**
: Ative o *Cliente OpenSSH* nos recursos opcionais do Windows.

**O painel de arquivos diz que a senha ou chave foi recusada**
: Confira o usuário e a chave na sessão. Chaves com senha (passphrase) pedem a senha ao conectar.

**Caracteres estranhos no prompt**
: Temas de prompt como oh-my-posh usam símbolos especiais. Instale uma *Nerd Font*: o RustTerm a encontra sozinho.

**O instalador diz “Feche o RustTerm e tente de novo”**
: Feche todas as janelas do RustTerm e rode o instalador de novo.

---

Desenvolvido por **Alexandre Souza** · [www.uaio.com.br](https://www.uaio.com.br) · Instagram [@alexandre.souza.eng](https://www.instagram.com/alexandre.souza.eng) · [alexandre@uaio.com.br](mailto:alexandre@uaio.com.br)
