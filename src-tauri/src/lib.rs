mod auto_reload_commands;
mod document;
mod drop_file;
mod file_guard;
mod file_stamp;
mod native_links;
mod native_open;
mod navigation;
mod reading_session_commands;
mod recent_commands;
mod reload_commands;
mod renderer;
mod search;
mod session;
mod session_commands;
pub mod settings;
mod settings_commands;
mod startup;

use tauri::Manager;

#[tauri::command]
async fn render_example(app: tauri::AppHandle) -> Option<String> {
    let warning = startup::initial_document(app.clone()).await;
    if let Ok(mut documents) = app.state::<session::Session>().0.lock() {
        documents.finish_startup(warning.is_some());
    }
    startup::finish_initial(&app);
    warning
}

pub fn run() {
    let builder = tauri::Builder::default()
        .manage(session::Session::default())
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
        .setup(|app| {
            let directory = app.path().app_config_dir().ok();
            let settings = settings::SettingsStore::new(directory.clone());
            app.manage(settings::recent::RecentStore::new(directory));
            app.manage(settings);
            Ok(())
        })
        .menu(native_open::menu)
        .on_menu_event(|app, event| {
            if let Some(script) = native_open::zoom_event(event.id().as_ref()) {
                if let Some(window) = app.get_webview_window("main")
                    && let Err(error) = window.eval(script)
                {
                    eprintln!("ArkhMD: native zoom failed: {error}");
                }
                return;
            }
            if event.id() == native_open::FIND_ID {
                if let Some(window) = app.get_webview_window("main")
                    && let Err(error) =
                        window.eval("window.dispatchEvent(new Event('arkhmd-find'));")
                {
                    eprintln!("ArkhMD: native find failed: {error}");
                }
                return;
            }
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
                && matches!(event, tauri::WindowEvent::CloseRequested { .. })
            {
                reading_session_commands::checkpoint_on_close(window.app_handle());
            }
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
            native_open::open_document_dialog,
            native_links::open_external_link,
            search::search_document,
            session_commands::list_documents,
            session_commands::select_document,
            session_commands::close_document,
            settings_commands::get_settings,
            settings_commands::save_settings,
            settings_commands::get_graphics,
            settings_commands::save_graphics,
            recent_commands::get_recent,
            recent_commands::open_recent,
            recent_commands::remove_recent,
            recent_commands::clear_recent,
            recent_commands::set_recent_enabled,
            auto_reload_commands::get_auto_reload,
            auto_reload_commands::set_auto_reload,
            auto_reload_commands::auto_reload_document,
            reload_commands::check_document_change,
            reload_commands::reload_document,
            reading_session_commands::get_session_restore,
            reading_session_commands::set_session_restore,
            reading_session_commands::checkpoint_session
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
