fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "render_example",
            "render_document",
            "open_document_dialog",
            "open_external_link",
        ]),
    ))
    .expect("failed to build ArkhMD");
}
