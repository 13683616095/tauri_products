use crate::navigation_config::{internal_url_allowed, Mode, Policy};
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};
use tauri::{
    webview::{NewWindowFeatures, NewWindowResponse},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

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
