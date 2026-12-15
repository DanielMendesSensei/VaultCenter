use std::{env, fs, path::PathBuf};

// Only repository-owned catalogues are bundled. The locale received over IPC
// is never used as a filesystem path, even in development.
fn bundle_locales() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/native-locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("native locales")
        .map(|entry| entry.expect("native locale").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    let mut code = format!("static BUNDLES: [Bundle; {}] = [\n", files.len());
    for path in files {
        let locale = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("locale name");
        assert!(locale
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-'));
        code.push_str(&format!(
            "({locale:?}, include_str!({path:?}), OnceLock::new()),\n"
        ));
    }
    code.push_str("];");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("locales.rs");
    fs::write(output, code).expect("bundle native locales");
}

fn main() {
    bundle_locales();
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["dispatch"])),
    )
    .expect("Tauri build");
}
