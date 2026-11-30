#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod external_navigation;
#[cfg(windows)]
mod native_popup;
mod navigation_config;
#[cfg(windows)]
mod notice;
mod tab_manager;
mod tab_registry;
mod window_manager;

use navigation_config::{Mode, Policy};

fn main() {
    let policy = Policy::embedded().expect("运行配置无效，请重新打包");
    let mut context = tauri::generate_context!();
    // Create the configured windows ourselves so the handler is installed before loading the site.
    let windows: Vec<_> = context
        .config()
        .app
        .windows
        .iter()
        .filter(|window| window.create)
        .cloned()
        .collect();
    for window in &mut context.config_mut().app.windows {
        window.create = false;
    }

    tauri::Builder::default()
        .manage(policy.clone())
        .manage(window_manager::WindowPages::default())
        .invoke_handler(tauri::generate_handler![
            tab_manager::tabs_snapshot,
            tab_manager::tabs_select,
            tab_manager::tabs_close
        ])
        .setup(move |app| {
            for config in &windows {
                if policy.mode == Mode::Tab {
                    tab_manager::start(app, config)?;
                } else {
                    window_manager::start(app, config)?;
                }
            }
            Ok(())
        })
        .run(context)
        .expect("启动线上 URL 打包应用失败");
}
