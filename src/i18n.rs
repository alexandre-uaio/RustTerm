//! Interface language: English or Brazilian Portuguese.
//!
//! Texts are written in English in the code and passed through `tr`, which
//! returns the Portuguese version when that language is chosen. Texts with
//! values use `{}` placeholders and are filled with `f`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    English,
    PortugueseBr,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::PortugueseBr, Language::English];
    pub fn label(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::PortugueseBr => "Português (Brasil)",
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(1);

pub fn set(lang: Language) {
    CURRENT.store(if lang == Language::English { 0 } else { 1 }, Ordering::Relaxed);
}

pub fn current() -> Language {
    if CURRENT.load(Ordering::Relaxed) == 0 {
        Language::English
    } else {
        Language::PortugueseBr
    }
}

/// Translates an interface text.
pub fn tr(en: &'static str) -> &'static str {
    if current() == Language::English {
        return en;
    }
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| PT.iter().copied().collect()).get(en).copied().unwrap_or(en)
}

/// Fills the `{}` placeholders of a (translated) text, in order.
pub fn f(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.get(i) {
            out.push_str(&a.to_string());
        }
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

const PT: &[(&str, &str)] = &[
    // menus and toolbar
    ("Terminal", "Terminal"),
    ("Sessions", "Sessões"),
    ("View", "Exibir"),
    ("Tools", "Ferramentas"),
    ("Settings", "Configurações"),
    ("Help", "Ajuda"),
    ("🖥  New {}", "🖥  Novo {}"),
    ("Close tab        Ctrl+Shift+W", "Fechar aba        Ctrl+Shift+W"),
    ("Quit", "Sair"),
    ("✚  New session…   Ctrl+Shift+N", "✚  Nova sessão…   Ctrl+Shift+N"),
    ("Side panel", "Painel lateral"),
    ("Larger text", "Texto maior"),
    ("Smaller text", "Texto menor"),
    ("🔀  SSH tunnels…", "🔀  Túneis SSH…"),
    ("📡  Port scanner…", "📡  Verificador de portas…"),
    ("🔑  Generate an SSH key…", "🔑  Gerar uma chave SSH…"),
    ("Type in all terminals (MultiExec)", "Digitar em todos os terminais (MultiExec)"),
    ("⚙  Preferences…", "⚙  Preferências…"),
    ("☀  Light theme", "☀  Tema claro"),
    ("🌙  Dark theme", "🌙  Tema escuro"),
    ("⌨  Shortcuts and tips", "⌨  Atalhos e dicas"),
    ("ℹ  About RustTerm", "ℹ  Sobre o RustTerm"),
    ("🌐  Language", "🌐  Idioma"),
    ("Session", "Sessão"),
    ("Create a new saved session", "Criar uma nova sessão salva"),
    ("Open a local terminal (Ctrl+Shift+T)", "Abrir um terminal local (Ctrl+Shift+T)"),
    ("Split", "Dividir"),
    ("Show several terminals at once", "Mostrar vários terminais ao mesmo tempo"),
    ("MultiExec", "MultiExec"),
    ("Type in every open terminal at the same time (Ctrl+Shift+M)", "Digitar em todos os terminais abertos ao mesmo tempo (Ctrl+Shift+M)"),
    ("Tunneling", "Túneis"),
    ("SSH port forwarding", "Redirecionamento de portas SSH"),
    ("Scanner", "Portas"),
    ("Find open ports on a host", "Encontrar portas abertas em um host"),
    ("Keygen", "Chaves"),
    ("Create an SSH key pair", "Criar um par de chaves SSH"),
    ("About", "Sobre"),
    ("Connect", "Conectar"),
    ("Quick connect: user@host:port", "Conexão rápida: usuário@host:porta"),
    ("SSH key generator", "Gerador de chaves SSH"),
    // split modes
    ("Single terminal", "Um terminal"),
    ("Two side by side", "Dois lado a lado"),
    ("Two stacked", "Dois empilhados"),
    ("Four in a grid", "Quatro em grade"),
    // status bar
    ("{} saved sessions  ·  ready", "{} sessões salvas  ·  pronto"),
    ("stopped", "parado"),
    ("running", "em execução"),
    ("  ·  not saved", "  ·  não salvo"),
    ("Session \"{}\" not found", "Sessão \"{}\" não encontrada"),
    ("Portable mode", "Modo portátil"),
    ("✏  Rename tab…", "✏  Renomear aba…"),
    ("↺  Automatic name", "↺  Nome automático"),
    ("✖  Close tab", "✖  Fechar aba"),
    ("Rename tab", "Renomear aba"),
    ("Name for this tab", "Nome para esta aba"),
    ("Leave it empty to go back to the automatic name.", "Deixe vazio para voltar ao nome automático."),
    ("Double-click or right-click to rename", "Clique duas vezes ou com o botão direito para renomear"),
    ("Terminal font", "Fonte do terminal"),
    ("Line spacing", "Espaço entre linhas"),
    ("Smaller values join the lines of drawings made with characters (banners, boxes)", "Valores menores juntam as linhas de desenhos feitos com caracteres (banners, molduras)"),
    ("Keep text readable on coloured backgrounds", "Manter o texto legível sobre fundos coloridos"),
    ("Shows the text in black or white when its colour would be hard to read on the background (for example folders listed by ls on green)", "Mostra o texto em preto ou branco quando a cor dele ficaria difícil de ler sobre o fundo (por exemplo, pastas listadas pelo ls em verde)"),
    ("Automatic (system font)", "Automática (fonte do sistema)"),
    ("Hack (built in)", "Hack (embutida)"),
    ("⬆  Export sessions…", "⬆  Exportar sessões…"),
    ("⬇  Import sessions…", "⬇  Importar sessões…"),
    ("🗁  Open settings folder", "🗁  Abrir pasta de configurações"),
    ("Export sessions…", "Exportar sessões…"),
    ("Import sessions…", "Importar sessões…"),
    ("Export sessions", "Exportar sessões"),
    ("Save your sessions to a file to use on another computer", "Salvar suas sessões num arquivo para usar em outro computador"),
    ("Add the sessions from a file exported on another computer", "Adicionar as sessões de um arquivo exportado em outro computador"),
    ("{} sessions exported to {}", "{} sessões exportadas para {}"),
    ("Could not export: {}", "Não foi possível exportar: {}"),
    ("Could not import: {}", "Não foi possível importar: {}"),
    ("Imported {} sessions, {} tunnels and {} macros", "Importadas {} sessões, {} túneis e {} macros"),
    (" ({} already here were skipped)", " ({} que já existiam foram ignoradas)"),
    (". {} use a key file that is not on this computer: copy your .ssh folder too", ". {} usam um arquivo de chave que não está neste computador: copie também sua pasta .ssh"),
    ("This is not a RustTerm settings file.", "Este não é um arquivo de configurações do RustTerm."),
    ("Your sessions and settings are saved in:", "Suas sessões e configurações ficam salvas em:"),
    ("🗁 Open folder", "🗁 Abrir pasta"),
    ("⬆ Export…", "⬆ Exportar…"),
    ("⬇ Import…", "⬇ Importar…"),
    ("To use them on another computer, export here and import there.", "Para usar em outro computador, exporte aqui e importe lá."),
    ("Saves your {} sessions, {} tunnels, macros and preferences to one file. On the other computer, open RustTerm and use Sessions › Import sessions.", "Salva suas {} sessões, {} túneis, macros e preferências num único arquivo. No outro computador, abra o RustTerm e use Sessões › Importar sessões."),
    ("Include saved passwords", "Incluir as senhas salvas"),
    ("⚠ Passwords are written to the file as plain text. Keep it safe and delete it after importing.", "⚠ As senhas ficam no arquivo como texto simples. Guarde-o com cuidado e apague depois de importar."),
    ("Private key files are not copied: also copy your .ssh folder if your sessions use keys.", "Os arquivos de chave privada não são copiados: copie também sua pasta .ssh se as sessões usam chaves."),
    ("tunnel", "túnel"),
    ("tunnels", "túneis"),
    ("⌨ MultiExec ON", "⌨ MultiExec LIGADO"),
    ("Copied to clipboard", "Copiado para a área de transferência"),
    ("Could not save settings: {}", "Não foi possível salvar as configurações: {}"),
    ("This tunnel has no SSH server set.", "Este túnel não tem servidor SSH definido."),
    ("Tunnel \"{}\" started", "Túnel \"{}\" iniciado"),
    ("That file looks binary; download it instead.", "Esse arquivo parece binário; baixe-o em vez de editar."),
    ("Open an SSH session with the file browser connected to upload files.", "Abra uma sessão SSH com o navegador de arquivos conectado para enviar arquivos."),
    ("Saving {}", "Salvando {}"),
    ("The SSH session for this file is closed; cannot save.", "A sessão SSH deste arquivo foi fechada; não é possível salvar."),
    // tabs and home
    ("Home", "Início"),
    ("Close tab", "Fechar aba"),
    ("New terminal", "Novo terminal"),
    ("🖥  {}", "🖥  {}"),
    ("✚  New session…", "✚  Nova sessão…"),
    ("Terminals, SSH, file transfer and tunnels in one window", "Terminais, SSH, transferência de arquivos e túneis em uma só janela"),
    ("Start local terminal", "Abrir terminal local"),
    ("New session", "Nova sessão"),
    ("SSH server, shell or program", "Servidor SSH, shell ou programa"),
    ("Recent sessions", "Sessões recentes"),
    ("Saved sessions will show up here.", "As sessões salvas aparecerão aqui."),
    ("✏  Edit", "✏  Editar"),
    ("Good to know", "Bom saber"),
    ("Select text in a terminal to copy it; right-click to paste.", "Selecione texto no terminal para copiá-lo; clique com o botão direito para colar."),
    ("MultiExec types the same keys in every open terminal — handy for several servers.", "O MultiExec digita as mesmas teclas em todos os terminais abertos — útil para vários servidores."),
    ("The 🗀 panel on the left browses the files of the SSH session you're looking at.", "O painel 🗀 à esquerda mostra os arquivos da sessão SSH que você está vendo."),
    ("Split shows two or four terminals at once; click one to type in it.", "Dividir mostra dois ou quatro terminais ao mesmo tempo; clique em um para digitar nele."),
    ("Ctrl+Shift+T opens a terminal, Ctrl+Shift+W closes a tab, Ctrl+Shift+⬅/➡ switches tabs.", "Ctrl+Shift+T abre um terminal, Ctrl+Shift+W fecha uma aba, Ctrl+Shift+⬅/➡ troca de aba."),
    // editor and terminal
    ("💾 Save", "💾 Salvar"),
    ("↺ Revert", "↺ Desfazer alterações"),
    ("💾 not saved", "💾 não salvo"),
    ("Could not start   ·   R: try again   ·   Enter: close tab", "Não foi possível iniciar   ·   R: tentar de novo   ·   Enter: fechar aba"),
    ("Session ended   ·   R: restart   ·   Enter: close tab", "Sessão encerrada   ·   R: reiniciar   ·   Enter: fechar aba"),
    ("⬆ {} lines up", "⬆ {} linhas acima"),
    // side panels
    ("Remote files (SFTP)", "Arquivos remotos (SFTP)"),
    ("Macros", "Macros"),
    ("✚ New", "✚ Nova"),
    ("New session", "Nova sessão"),
    ("🔍 Filter sessions", "🔍 Filtrar sessões"),
    ("User sessions", "Sessões do usuário"),
    ("No sessions found. Click “✚ New” to add a server.", "Nenhuma sessão encontrada. Clique em “✚ Nova” para adicionar um servidor."),
    ("▶  Connect", "▶  Conectar"),
    ("🗋  Duplicate", "🗋  Duplicar"),
    ("🗑  Delete", "🗑  Excluir"),
    ("Double-click to connect · right-click for more", "Clique duas vezes para conectar · botão direito para mais opções"),
    ("{} — double-click to connect", "{} — clique duas vezes para conectar"),
    ("Remote files", "Arquivos remotos"),
    ("Open an SSH session: its files appear here, ready to download, upload, rename or edit.", "Abra uma sessão SSH: os arquivos dela aparecem aqui, prontos para baixar, enviar, renomear ou editar."),
    ("The file browser works with SSH sessions. This tab is a local terminal.", "O navegador de arquivos funciona com sessões SSH. Esta aba é um terminal local."),
    ("Connecting…", "Conectando…"),
    ("Password (or key passphrase):", "Senha (ou frase da chave):"),
    ("🗀 Open file browser", "🗀 Abrir navegador de arquivos"),
    ("Keys in your .ssh folder and the SSH agent are tried first.", "As chaves da sua pasta .ssh são tentadas primeiro."),
    ("Parent folder", "Pasta acima"),
    ("Refresh", "Atualizar"),
    ("Home folder", "Pasta inicial"),
    ("New folder", "Nova pasta"),
    ("Upload files here", "Enviar arquivos para cá"),
    ("Download", "Baixar"),
    ("Rename", "Renomear"),
    ("Delete", "Excluir"),
    ("Folder name", "Nome da pasta"),
    ("Create", "Criar"),
    ("Delete “{}”{}?", "Excluir “{}”{}?"),
    (" and everything inside", " e tudo o que há dentro"),
    ("Cancel", "Cancelar"),
    ("🗁  Open", "🗁  Abrir"),
    ("📝  Edit", "📝  Editar"),
    ("⬇  Download…", "⬇  Baixar…"),
    ("✏  Rename", "✏  Renomear"),
    ("Drop files on the window to upload them here.", "Arraste arquivos para a janela para enviá-los para cá."),
    ("Uploading…", "Enviando…"),
    ("Downloading {}…", "Baixando {}…"),
    ("Files over 5 MB open best after downloading.", "Arquivos acima de 5 MB abrem melhor depois de baixados."),
    ("LOCAL TERMINALS", "TERMINAIS LOCAIS"),
    ("NETWORK", "REDE"),
    ("SSH tunnels", "Túneis SSH"),
    ("Port scanner", "Verificador de portas"),
    ("Ping a host", "Ping em um host"),
    ("Ping {}", "Ping {}"),
    ("KEYS", "CHAVES"),
    ("Generate an SSH key", "Gerar uma chave SSH"),
    ("Open my .ssh folder", "Abrir minha pasta .ssh"),
    ("THIS APP", "ESTE APLICATIVO"),
    ("Preferences", "Preferências"),
    ("Open settings folder", "Abrir pasta de configurações"),
    ("Ping uses the address typed in Quick connect.", "O ping usa o endereço digitado em Conexão rápida."),
    ("Saved commands sent with one click. With MultiExec on, they go to every terminal.", "Comandos salvos enviados com um clique. Com o MultiExec ligado, vão para todos os terminais."),
    ("Send to terminal", "Enviar para o terminal"),
    // session kinds and shells
    ("SSH", "SSH"),
    ("Local shell", "Shell local"),
    ("Program", "Programa"),
    ("Windows PowerShell", "Windows PowerShell"),
    ("PowerShell 7", "PowerShell 7"),
    ("Command Prompt", "Prompt de Comando"),
    ("WSL (Linux)", "WSL (Linux)"),
    ("Git Bash", "Git Bash"),
    ("Login shell", "Shell de login"),
    ("Local (this PC ➡ remote)", "Local (este PC ➡ remoto)"),
    ("Remote (remote ➡ this PC)", "Remoto (remoto ➡ este PC)"),
    ("Dynamic (SOCKS proxy)", "Dinâmico (proxy SOCKS)"),
    ("SOCKS on localhost:{}", "SOCKS em localhost:{}"),
    // session dialog
    ("Edit session", "Editar sessão"),
    ("Server", "Servidor"),
    ("example.com or 192.168.1.10", "exemplo.com ou 192.168.1.10"),
    ("User name", "Usuário"),
    ("optional", "opcional"),
    ("Port", "Porta"),
    ("Shell", "Shell"),
    ("Start folder", "Pasta inicial"),
    ("home folder", "pasta pessoal"),
    ("Browse…", "Procurar…"),
    ("Command line", "Linha de comando"),
    ("e.g. python, docker exec -it web sh", "ex.: python, docker exec -it web sh"),
    ("Name", "Nome"),
    ("shown in the list", "exibido na lista"),
    ("Folder", "Pasta"),
    ("pick", "escolher"),
    ("Advanced SSH settings", "Configurações SSH avançadas"),
    ("Private key", "Chave privada"),
    ("Saved password", "Senha salva"),
    ("Extra options", "Opções extras"),
    ("e.g. -J jump@host", "ex.: -J salto@host"),
    ("Keep the connection alive", "Manter a conexão ativa"),
    ("Compress traffic", "Comprimir o tráfego"),
    ("Open the file browser automatically", "Abrir o navegador de arquivos automaticamente"),
    ("A saved password is stored unencrypted in your settings file; keys are safer.", "A senha salva fica sem criptografia no arquivo de configurações; chaves são mais seguras."),
    ("Save and connect", "Salvar e conectar"),
    ("Save", "Salvar"),
    // preferences
    ("Window theme", "Tema da janela"),
    ("🌙 Dark", "🌙 Escuro"),
    ("☀ Light", "☀ Claro"),
    ("Terminal colours", "Cores do terminal"),
    ("Midnight", "Meia-noite"),
    ("Solarized", "Solarizado"),
    ("Ocean", "Oceano"),
    ("Paper (light)", "Papel (claro)"),
    ("Text size", "Tamanho do texto"),
    ("Default terminal", "Terminal padrão"),
    ("History lines", "Linhas de histórico"),
    ("Language", "Idioma"),
    ("Copy text as soon as it is selected", "Copiar o texto assim que for selecionado"),
    ("Paste with a right-click", "Colar com o botão direito"),
    ("Ask before closing a running terminal", "Perguntar antes de fechar um terminal em execução"),
    ("History lines apply to terminals opened from now on.", "As linhas de histórico valem para os terminais abertos a partir de agora."),
    // tunnels
    ("🔀 SSH tunnels", "🔀 Túneis SSH"),
    ("Forward ports through an SSH server. Tunnels keep running while this window is closed.", "Redirecione portas através de um servidor SSH. Os túneis continuam ativos com esta janela fechada."),
    ("No tunnels yet.", "Nenhum túnel ainda."),
    ("Status", "Situação"),
    ("Forwarding", "Redirecionamento"),
    ("Through", "Através de"),
    ("▶ running", "▶ ativo"),
    ("⏹ stopped (see console)", "⏹ parado (veja o console)"),
    ("⏹ stopped", "⏹ parado"),
    ("⏹ Stop", "⏹ Parar"),
    ("▶ Start", "▶ Iniciar"),
    ("🖵 Console", "🖵 Console"),
    ("See the connection output and answer prompts", "Ver a saída da conexão e responder às perguntas"),
    ("Edit", "Editar"),
    ("✚ New tunnel", "✚ Novo túnel"),
    ("New tunnel", "Novo túnel"),
    ("Edit tunnel", "Editar túnel"),
    ("e.g. Database", "ex.: Banco de dados"),
    ("Type", "Tipo"),
    ("Port on the server", "Porta no servidor"),
    ("Port on this PC", "Porta neste PC"),
    ("Destination host", "Host de destino"),
    ("Destination port", "Porta de destino"),
    ("SSH server", "Servidor SSH"),
    ("copy from a saved session", "copiar de uma sessão salva"),
    ("SSH port", "Porta SSH"),
    ("Start when the app opens", "Iniciar quando o aplicativo abrir"),
    ("Preview: {}", "Prévia: {}"),
    ("Tunnel {}", "Túnel {}"),
    ("Tunnel console — {}", "Console do túnel — {}"),
    // scanner
    ("📡 Port scanner", "📡 Verificador de portas"),
    ("Host", "Host"),
    ("Ports", "Portas"),
    ("to", "até"),
    ("Wait per port", "Espera por porta"),
    ("▶ Scan", "▶ Verificar"),
    ("No open ports found.", "Nenhuma porta aberta encontrada."),
    ("Open ports will be listed here.", "As portas abertas serão listadas aqui."),
    ("Cannot find host \"{}\"", "Host \"{}\" não encontrado"),
    // macros
    ("Macro", "Macro"),
    ("Commands (one per line; Enter is pressed after each)", "Comandos (um por linha; Enter é pressionado após cada um)"),
    // help
    ("Shortcuts and tips", "Atalhos e dicas"),
    ("New local terminal", "Novo terminal local"),
    ("Previous / next tab", "Aba anterior / próxima"),
    ("MultiExec on / off", "Ligar / desligar MultiExec"),
    ("Select with the mouse", "Selecionar com o mouse"),
    ("Copy", "Copiar"),
    ("Right-click, Ctrl+V, Shift+Insert", "Botão direito, Ctrl+V, Shift+Insert"),
    ("Paste", "Colar"),
    ("Ctrl+C with a selection", "Ctrl+C com uma seleção"),
    ("Copy (otherwise interrupts)", "Copiar (sem seleção, interrompe)"),
    ("Mouse wheel", "Roda do mouse"),
    ("Scroll back through history", "Rolar pelo histórico"),
    ("Ctrl+S in the editor", "Ctrl+S no editor"),
    ("Save the remote file", "Salvar o arquivo remoto"),
    ("SSH connections use the OpenSSH client that comes with Windows.", "As conexões SSH usam o cliente OpenSSH que vem com o Windows."),
    // close dialog
    ("Close this tab?", "Fechar esta aba?"),
    ("It is still running (or has unsaved changes). Close it anyway?", "Ela ainda está em execução (ou tem alterações não salvas). Fechar mesmo assim?"),
    ("Close", "Fechar"),
    ("Keep open", "Manter aberta"),
    // about
    ("About RustTerm", "Sobre o RustTerm"),
    ("Version {}", "Versão {}"),
    ("Developer", "Desenvolvedor"),
    ("Website", "Site"),
    ("Instagram", "Instagram"),
    ("E-mail", "E-mail"),
    ("Built with Rust and egui.", "Feito com Rust e egui."),
    ("OK", "OK"),
    // file browser messages
    ("Connected to {}", "Conectado a {}"),
    ("Cannot open {}: {}", "Não foi possível abrir {}: {}"),
    ("Downloaded {} ({})", "Baixado {} ({})"),
    ("Uploaded {} ({})", "Enviado {} ({})"),
    ("Created folder {}", "Pasta {} criada"),
    ("Deleted {}", "{} excluído"),
    ("Renamed to {}", "Renomeado para {}"),
    ("Saved {}", "{} salvo"),
    ("Could not start the network engine: {}", "Não foi possível iniciar o mecanismo de rede: {}"),
    ("{}:{} did not answer in time.", "{}:{} não respondeu a tempo."),
    ("Could not connect to {}:{}: {}", "Não foi possível conectar a {}:{}: {}"),
    ("A password or key is needed to open the file browser.", "É preciso uma senha ou chave para abrir o navegador de arquivos."),
    ("Sign-in refused ({} tried). Check the user name and password.", "Login recusado ({} tentado). Verifique o usuário e a senha."),
    ("The server refused the file transfer channel: {}", "O servidor recusou o canal de transferência de arquivos: {}"),
    ("password", "senha"),
    ("key", "chave"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_language() {
        set(Language::PortugueseBr);
        assert_eq!(tr("Sessions"), "Sessões");
        assert_eq!(f(tr("Connected to {}"), &[&"srv"]), "Conectado a srv");
        set(Language::English);
        assert_eq!(tr("Sessions"), "Sessions");
        set(Language::PortugueseBr);
    }
}
