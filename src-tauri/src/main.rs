#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod external_navigation;

use tauri::{webview::NewWindowResponse, WebviewWindowBuilder};

fn main() {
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
        .setup(move |app| {
            for config in &windows {
                WebviewWindowBuilder::from_config(app, config)?
                    .on_new_window(|url, _features| {
                        if let Err(error) =
                            external_navigation::open_requested_url(&url, |address| {
                                open::that_detached(address)
                            })
                        {
                            eprintln!("无法打开系统默认浏览器：{error}");
                        }
                        NewWindowResponse::Deny
                    })
                    .build()?;
            }
            Ok(())
        })
        .run(context)
        .expect("启动线上 URL 打包应用失败");
}
