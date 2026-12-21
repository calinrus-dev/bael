mod commands;
mod commands_analysis;
mod registry;

#[cfg(target_os = "windows")]
use tauri::Manager;

pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|_app| {
            #[cfg(target_os = "windows")]
            if let Some(window) = _app.get_webview_window("main") {
                // Prefer Win11 Mica Alt (tabbed), falling back to Mica; safely ignore on Win10.
                let _ = window_vibrancy::apply_tabbed(&window, Some(true))
                    .or_else(|_| window_vibrancy::apply_mica(&window, Some(true)));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_projects,
            commands::add_project,
            commands::remove_project,
            commands::load_workspace_snapshot,
            commands::pack_context,
            commands::copy_markdown,
            commands::save_markdown,
            commands::get_agent_status,
            commands_analysis::outline_file,
            commands_analysis::slice_symbol,
            commands_analysis::build_graph,
            commands_analysis::compute_impact,
            commands_analysis::run_audit,
        ]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        eprintln!("bael-desktop error: {err}");
        std::process::exit(1);
    }
}
