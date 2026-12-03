mod document;
mod drop_file;
mod native_links;
mod native_open;
mod navigation;
mod renderer;
mod startup;

use tauri::Manager;

#[tauri::command]
async fn render_example(app: tauri::AppHandle) -> startup::InitialDocument {
    let document = startup::initial_document(app.clone()).await;
    startup::finish_initial(&app);
    document
}

pub fn run() {
    let builder = tauri::Builder::default()
        .manage(startup::Startup::new())
        .manage(startup::ForwardedLaunches::default());
    // Register before other plugins so secondary processes exit before opening a window.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(startup::forwarded));
    let app = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .menu(native_open::menu)
        .on_menu_event(|app, event| {
            if event.id() == native_open::OPEN_ID
                && let Err(error) = native_open::open_dialog(app)
            {
                eprintln!("ArkhMD: native dialog failed: {error}");
            }
        })
        .plugin(
            tauri::plugin::Builder::<_, ()>::new("reader-navigation")
                .on_navigation(|webview, url| {
                    let dev_url = if tauri::is_dev() {
                        webview.config().build.dev_url.as_ref()
                    } else {
                        None
                    };
                    navigation::allowed(url, dev_url)
                })
                .build(),
        )
        .on_window_event(|window, event| {
            if window.label() == "main"
                && let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) =
                    event
            {
                eprintln!("ArkhMD: native window drop ({} file(s))", paths.len());
                if let Some(reader) = window.get_webview_window("main") {
                    drop_file::handle(reader, paths);
                } else {
                    eprintln!("ArkhMD: main WebviewWindow unavailable");
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            render_example,
            document::render_document,
            native_open::open_document_dialog,
            native_links::open_external_link
        ])
        .build(tauri::generate_context!())
        .expect("failed to build ArkhMD");
    #[cfg(target_os = "macos")]
    app.run(|app, event| {
        if let tauri::RunEvent::Opened { urls, .. } = event {
            startup::opened(app, &urls);
        }
    });
    #[cfg(not(target_os = "macos"))]
    app.run(|_, _| {});
}
