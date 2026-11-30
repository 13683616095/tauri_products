use crate::navigation_config::{internal_url_allowed, Mode, Policy};
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};
use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

/// Register the native host before WebView2 enters its message-pumping startup.
/// Install policy while blank, then load untrusted remote scripts.
pub fn start(
    app: &tauri::App,
    config: &tauri::utils::config::WindowConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let target = match &config.url {
        WebviewUrl::External(url) => url.clone(),
        _ => return Err("产品主页面需要 HTTP/HTTPS URL".into()),
    };
    let mut host_config = config.clone();
    host_config.maximized = false;
    let host = tauri::WindowBuilder::from_config(app, &host_config)?.build()?;
    let mut view_config = config.clone();
    view_config.url = WebviewUrl::External(Url::parse("about:blank")?);
    let handle = app.handle().clone();
    let view = host.add_child(
        tauri::WebviewBuilder::from_config(&view_config)
            .on_new_window(move |url, features| route(&handle, url, features)),
        tauri::PhysicalPosition::new(0, 0),
        host.inner_size()?,
    )?;
    view.set_auto_resize(true)?;
    #[cfg(windows)]
    install_root_close(&view)?;
    let shutdown = app.handle().clone();
    host.on_window_event(move |event| {
        if matches!(event, WindowEvent::CloseRequested { .. }) {
            for (label, popup) in shutdown.webview_windows() {
                if label.starts_with("popup-") {
                    let _ = popup.close();
                }
            }
        }
    });
    view.navigate(target)?;
    if config.maximized && !config.fullscreen {
        host.maximize()?;
    }
    Ok(())
}

/// A child WebView's default native close destroys only its content HWND.
/// Close the registered host after the COM callback returns as well.
#[cfg(windows)]
fn install_root_close(view: &tauri::Webview) -> Result<(), String> {
    let app = view.app_handle().clone();
    let host_label = view.window().label().to_string();
    let (sender, receiver) = std::sync::mpsc::channel();
    view.with_webview(move |native| {
        let result = (|| -> windows::core::Result<()> {
            let core = unsafe { native.controller().CoreWebView2()? };
            let mut token = 0;
            unsafe {
                core.add_WindowCloseRequested(
                    &webview2_com::WindowCloseRequestedEventHandler::create(Box::new(
                        move |_, _| {
                            let task_app = app.clone();
                            let label = host_label.clone();
                            if let Err(error) = crate::native_popup::enqueue(&app, move || {
                                if let Some(host) = task_app.get_window(&label) {
                                    let _ = host.close();
                                }
                            }) {
                                crate::tab_manager::report_error(&app, error);
                            }
                            Ok(())
                        },
                    )),
                    &mut token,
                )?;
            }
            // The core owns this callback until destruction; it captures no COM
            // object or WebView, so it cannot keep its own view alive.
            Ok(())
        })();
        let _ = sender.send(result.map_err(|error| error.to_string()));
    })
    .map_err(|error| error.to_string())?;
    receiver
        .recv()
        .map_err(|_| "Root close hook installation was interrupted".to_string())?
}

#[derive(Default)]
pub struct WindowPages {
    next: AtomicU64,
    open: Arc<AtomicUsize>,
}

pub fn route(
    app: &AppHandle,
    url: Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<tauri::Wry> {
    let policy = app.state::<Policy>();
    if policy.mode == Mode::ExternalBrowser {
        if let Err(error) = crate::external_navigation::open_requested_url(&url, |address| {
            open::that_detached(address)
        }) {
            crate::tab_manager::report_error(app, format!("无法启动系统默认浏览器：{error}"));
        }
        return NewWindowResponse::Deny;
    }
    if !internal_url_allowed(&url) {
        return NewWindowResponse::Deny;
    }
    let pages = app.state::<WindowPages>();
    if pages
        .open
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
            (count < policy.max_open_pages).then_some(count + 1)
        })
        .is_err()
    {
        crate::tab_manager::report_error(app, "已达到新窗口数量上限，请先关闭部分窗口".into());
        return NewWindowResponse::Deny;
    }
    let id = pages.next.fetch_add(1, Ordering::Relaxed) + 1;
    let counter = pages.open.clone();
    let handle = app.clone();
    let result = WebviewWindowBuilder::new(
        app,
        format!("popup-{id}"),
        WebviewUrl::External(Url::parse("about:blank").unwrap()),
    )
    .window_features(features)
    .inner_size(1000.0, 760.0)
    .min_inner_size(480.0, 360.0)
    .center()
    .title("新页面")
    .on_navigation(internal_url_allowed)
    .on_new_window(move |url, features| route(&handle, url, features))
    .on_document_title_changed(|window, title| {
        let title: String = title.chars().take(160).collect();
        let _ = window.set_title(&title);
    })
    .build();
    match result {
        Ok(window) => {
            window.on_window_event(move |event| {
                if matches!(event, WindowEvent::Destroyed) {
                    counter.fetch_sub(1, Ordering::AcqRel);
                }
            });
            NewWindowResponse::Create { window }
        }
        Err(error) => {
            counter.fetch_sub(1, Ordering::AcqRel);
            crate::tab_manager::report_error(app, format!("无法创建新窗口：{error}"));
            NewWindowResponse::Deny
        }
    }
}
