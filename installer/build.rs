//! Embeds the RustTerm program (built first with `cargo build --release`)
//! into the installer, plus the installer's own icon.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=RUSTTERM_PAYLOAD");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let payload = std::env::var("RUSTTERM_PAYLOAD")
        .map(PathBuf::from)
        .unwrap_or_else(|_| manifest.join("..").join("target").join("release").join("rustterm.exe"));
    let payload = payload.canonicalize().unwrap_or_else(|_| {
        panic!(
            "RustTerm program not found at {}. Build it first with: cargo build --release",
            payload.display()
        )
    });
    println!("cargo:rerun-if-changed={}", payload.display());
    println!("cargo:rustc-env=RUSTTERM_PAYLOAD={}", payload.display());

    let icon = manifest.join("..").join("packaging").join("rustterm.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon.to_str().unwrap());
    res.set("ProductName", "RustTerm");
    res.set("FileDescription", "Instalador do RustTerm");
    res.set("CompanyName", "Alexandre Souza");
    res.set("LegalCopyright", "(c) 2026 Alexandre Souza - www.uaio.com.br");
    if let Err(e) = res.compile() {
        println!("cargo:warning=icon not embedded: {}", e);
    }
}
