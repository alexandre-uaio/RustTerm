//! Puts the icon and the version details into RustTerm.exe on Windows.

fn main() {
    println!("cargo:rerun-if-changed=packaging/rustterm.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("packaging/rustterm.ico");
    res.set("ProductName", "RustTerm");
    res.set("FileDescription", "RustTerm - terminal, SSH e SFTP");
    res.set("CompanyName", "Alexandre Souza");
    res.set("LegalCopyright", "(c) 2026 Alexandre Souza - www.uaio.com.br");
    if let Err(e) = res.compile() {
        // A missing resource compiler only costs the icon, never the build.
        println!("cargo:warning=icon not embedded: {}", e);
    }
}
