//! Separate CI-only executable. No test endpoint or command-line override is shipped in the product.
#[path = "../src/external_navigation.rs"]
mod external_navigation;
#[cfg(windows)]
#[path = "../src/native_popup.rs"]
mod native_popup;
#[path = "../src/navigation_config.rs"]
mod navigation_config;
#[cfg(windows)]
#[path = "../src/notice.rs"]
mod notice;
#[path = "../src/tab_manager.rs"]
mod tab_manager;
#[path = "../src/tab_registry.rs"]
mod tab_registry;
#[path = "../src/window_manager.rs"]
mod window_manager;

use navigation_config::{Mode, Policy};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicI32, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::Manager;

fn serve(mut stream: TcpStream, app: &tauri::AppHandle, status: &AtomicI32) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut request = Vec::new();
    let mut buffer = [0; 4096];
    let mut header_end = None;
    let mut content_length = 0;
    loop {
        let count = match stream.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(count) => count,
        };
        request.extend_from_slice(&buffer[..count]);
        if request.len() > 131072 {
            return;
        }
        if header_end.is_none() {
            if let Some(end) = request.windows(4).position(|part| part == b"\r\n\r\n") {
                header_end = Some(end + 4);
                let header = String::from_utf8_lossy(&request[..end]);
                content_length = header
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
            }
        }
        if header_end.is_some_and(|end| request.len() >= end + content_length) {
            break;
        }
    }
    let end = header_end.unwrap();
    let header = String::from_utf8_lossy(&request[..end]);
    let first = header.lines().next().unwrap_or("");
    let path = first.split_whitespace().nth(1).unwrap_or("/");
    let mut result = None;
    let body = if path == "/" {
        include_str!("../tests/fixtures/popup.html").to_string()
    } else if path == "/echo" {
        let data = serde_json::json!({"kind":"post-ok","body":String::from_utf8_lossy(&request[end..end+content_length]),"cookie":header.contains("probeSession=shared")});
        format!("<!doctype html><title>POST probe</title><script>window.opener.postMessage({data},location.origin);window.close();</script>")
    } else if path == "/done" {
        println!("PASS: about:blank/document.write, opener postMessage, named POST target, shared cookie, window.close");
        result = Some(0);
        "PASS".into()
    } else if path.starts_with("/fail?") {
        eprintln!("FAIL: {path}");
        result = Some(1);
        "FAIL".into()
    } else {
        "Not found".into()
    };
    let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nSet-Cookie: probeSession=shared; Path=/\r\nConnection: close\r\n\r\n{}", body.len(), body);
    let _ = stream.write_all(response.as_bytes());
    if let Some(code) = result {
        status.store(code, Ordering::Release);
        if code == 0 && app.state::<Policy>().mode == Mode::Window {
            // Reuse the production root close path: the app must exit naturally
            // after window.close(), otherwise the watchdog fails this probe.
            let handle = app.clone();
            app.run_on_main_thread(move || {
                if let Some(root) = handle.get_webview("main") {
                    let _ = root.eval("window.close()");
                }
            })
            .unwrap();
        } else {
            app.exit(code);
        }
    }
}

fn main() {
    let mode = match std::env::args().nth(1).as_deref() {
        Some("tab") => Mode::Tab,
        Some("window") => Mode::Window,
        _ => {
            eprintln!("Expected window or tab");
            std::process::exit(2);
        }
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url: tauri::Url = format!("http://{}/", listener.local_addr().unwrap())
        .parse()
        .unwrap();
    let status = Arc::new(AtomicI32::new(1));
    let exit_status = status.clone();
    let mut context = tauri::generate_context!();
    let mut config = context.config().app.windows[0].clone();
    config.url = tauri::WebviewUrl::External(url);
    config.title = "Navigation compatibility probe".into();
    config.maximized = true;
    config.width = 1000.0;
    config.height = 800.0;
    for item in &mut context.config_mut().app.windows {
        item.create = false;
    }
    tauri::Builder::default()
        .manage(Policy {
            mode,
            max_open_pages: 8,
        })
        .manage(window_manager::WindowPages::default())
        .invoke_handler(tauri::generate_handler![
            tab_manager::tabs_snapshot,
            tab_manager::tabs_select,
            tab_manager::tabs_close
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let timeout_app = handle.clone();
            let timeout_status = status.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(40));
                eprintln!("FAIL: native popup probe timed out");
                timeout_status.store(1, Ordering::Release);
                timeout_app.exit(1);
            });
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    serve(stream, &handle, &status);
                }
            });
            if mode == Mode::Tab {
                tab_manager::start(app, &config)?;
            } else {
                window_manager::start(app, &config)?;
            }
            Ok(())
        })
        .build(context)
        .expect("native popup probe failed to start")
        .run_return(|_, _| {});
    std::process::exit(exit_status.load(Ordering::Acquire));
}
