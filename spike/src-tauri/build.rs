// The app's own commands get permissions (allow-<command>), so a page may call only what a capability names.
fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&["go", "notify", "front", "update"]),
        ),
    )
    .expect("failed to run tauri-build");
}
