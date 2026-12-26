//! Declares which commands exist, so that only these can ever be allowed.

const COMMANDS: &[&str] = &["rpc", "listen", "save_text", "reveal", "restart"];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    if let Err(e) = tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)) {
        println!("cargo::error={e:#}");
    }
}
