//! A local tab strip above retained WebView2 content views.
//!
//! Registry guards never cross a Webview or Window call: creating a child can
//! pump Windows messages and re-enter a page/title/native-popup callback.

use std::{error::Error, sync::Mutex};

use tauri::{utils::config::WindowConfig, AppHandle, Manager, Url, Webview};

use crate::tab_registry::{Registry, Snapshot};

#[cfg(windows)]
use tauri::{
    webview::{PageLoadEvent, WebviewBuilder},
    window::WindowBuilder,
    PhysicalPosition, PhysicalSize, Rect, WebviewUrl, WindowEvent,
};
#[cfg(windows)]
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment;

#[cfg(windows)]
use crate::navigation_config::{internal_url_allowed, Policy};

const HOST: &str = "main";
const SHELL: &str = "shell";
const HOME: &str = "tab-home";
#[cfg(windows)]
const STRIP_HEIGHT: f64 = 24.0;

pub struct TabState(pub Mutex<Registry>);

fn with_registry<T>(
    app: &AppHandle,
    operation: impl FnOnce(&mut Registry) -> Result<T, String>,
) -> Result<T, String> {
    let state = app
        .try_state::<TabState>()
        .ok_or_else(|| "标签页管理器尚未初始化".to_string())?;
    let mut registry = state.0.lock().map_err(|_| "标签页状态不可用".to_string())?;
    operation(&mut registry)
}

fn shell_url_allowed(url: &Url) -> bool {
    let origin_allowed = match url.scheme() {
        "http" | "https" => url.host_str() == Some("tauri.localhost"),
        "tauri" => url.host_str() == Some("localhost"),
        _ => false,
    };
    origin_allowed
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.path() == "/tabs.html"
        && url.query().is_none()
        && url.fragment().is_none()
}

fn shell_caller_allowed(label: &str, url: &Url) -> bool {
    label == SHELL && shell_url_allowed(url)
}

fn authorize_shell(webview: &Webview) -> Result<(), String> {
    let url = webview
        .url()
        .map_err(|_| "无法验证标签栏来源".to_string())?;
    if !shell_caller_allowed(webview.label(), &url) {
        return Err("仅本地标签栏可以操作标签页".into());
    }
    Ok(())
}

pub fn report_error(app: &AppHandle, message: String) {
    // Low-level errors may contain a signed URL. Keep details in the trusted
    // local strip and use a fixed diagnostic so logs never expose that URL.
    eprintln!("标签页操作失败（详情见本地标签栏）");
    if app.try_state::<TabState>().is_some() {
        let _ = with_registry(app, |registry| {
            registry.error = Some(message);
            Ok(())
        });
    } else {
        #[cfg(windows)]
        crate::notice::show(message);
    }
}

#[tauri::command]
pub async fn tabs_snapshot(webview: Webview) -> Result<Snapshot, String> {
    authorize_shell(&webview)?;
    with_registry(webview.app_handle(), |registry| Ok(registry.snapshot()))
}

#[tauri::command]
pub async fn tabs_select(
    webview: Webview,
    id: String,
    focus_content: Option<bool>,
) -> Result<(), String> {
    authorize_shell(&webview)?;
    on_ui(webview.app_handle(), move |app| {
        with_registry(app, |registry| registry.select(&id))?;
        layout(app)?;
        if focus_content.unwrap_or(true) {
            focus_active(app)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn tabs_close(
    webview: Webview,
    id: String,
    focus_content: Option<bool>,
) -> Result<(), String> {
    authorize_shell(&webview)?;
    on_ui(webview.app_handle(), move |app| {
        close_tab(app, &id, focus_content.unwrap_or(true))
    })
    .await
}

// Keep the state change and all visibility operations in one UI task. Async
// commands may otherwise interleave layouts for different active tabs.
async fn on_ui(
    app: &AppHandle,
    operation: impl FnOnce(&AppHandle) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    let handle = app.clone();
    let (sender, mut receiver) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = sender.try_send(operation(&handle));
    })
    .map_err(|error| error.to_string())?;
    receiver
        .recv()
        .await
        .ok_or_else(|| "标签操作已取消".to_string())?
}

#[cfg(windows)]
fn content_builder(builder: WebviewBuilder<tauri::Wry>) -> WebviewBuilder<tauri::Wry> {
    builder
        .on_navigation(internal_url_allowed)
        .on_document_title_changed(|view, title| {
            let label = view.label().to_string();
            let _ = with_registry(view.app_handle(), |registry| {
                if let Some(tab) = registry.tabs.iter_mut().find(|tab| tab.id == label) {
                    tab.title = title;
                }
                Ok(())
            });
        })
        .on_page_load(|view, payload| {
            let label = view.label().to_string();
            let url = payload.url().to_string();
            let loading = matches!(payload.event(), PageLoadEvent::Started);
            let _ = with_registry(view.app_handle(), |registry| {
                if let Some(tab) = registry.tabs.iter_mut().find(|tab| tab.id == label) {
                    tab.url = url;
                    tab.loading = loading;
                }
                Ok(())
            });
        })
}

#[cfg(windows)]
fn uninstall_content(app: &AppHandle) {
    if let Some(host) = app.get_window(HOST) {
        for view in host.webviews() {
            if view.label() != SHELL {
                crate::native_popup::uninstall(&view);
            }
        }
    }
}

#[cfg(windows)]
pub fn start(app: &tauri::App, config: &WindowConfig) -> Result<(), Box<dyn Error>> {
    let policy = app.state::<Policy>();
    let home_url = match &config.url {
        WebviewUrl::External(url) if internal_url_allowed(url) => url.clone(),
        _ => return Err("标签页主页必须使用 HTTP 或 HTTPS 地址".into()),
    };
    if config.label != HOST {
        return Err("标签页模式需要 main 主窗口".into());
    }
    if !app.manage(TabState(Mutex::new(Registry::new(
        config.title.clone(),
        home_url.to_string(),
        policy.max_open_pages,
    )))) {
        return Err("标签页管理器已经初始化".into());
    }

    let host = WindowBuilder::from_config(app, config)?.build()?;
    let event_app = app.handle().clone();
    host.on_window_event(move |event| match event {
        WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
            if let Err(error) = layout(&event_app) {
                report_error(&event_app, error);
            }
        }
        WindowEvent::CloseRequested { .. } => uninstall_content(&event_app),
        _ => {}
    });

    let result = (|| -> Result<(), Box<dyn Error>> {
        let size = host.inner_size()?;
        host.add_child(
            WebviewBuilder::new(SHELL, WebviewUrl::App("tabs.html".into()))
                .on_navigation(shell_url_allowed),
            PhysicalPosition::new(0, 0),
            PhysicalSize::new(size.width, 1),
        )?;

        // Register popup and close handlers before the first remote script.
        // Keep the configured webview settings while giving the child its own
        // identity; the native host retains the original window settings.
        let mut home_config = config.clone();
        home_config.label = HOME.into();
        home_config.url = WebviewUrl::External(Url::parse("about:blank")?);
        let home = host.add_child(
            content_builder(WebviewBuilder::from_config(&home_config)),
            PhysicalPosition::new(0, 0),
            size,
        )?;
        crate::native_popup::install(&home)?;
        layout(app.handle())?;
        home.navigate(home_url)?;
        if config.maximized && !config.fullscreen {
            host.maximize()?;
        }
        Ok(())
    })();
    if result.is_err() {
        uninstall_content(app.handle());
        let _ = host.close();
    }
    result
}

#[cfg(not(windows))]
pub fn start(_app: &tauri::App, _config: &WindowConfig) -> Result<(), Box<dyn Error>> {
    Err("标签页模式仅支持 Windows WebView2".into())
}

#[cfg(windows)]
pub fn layout(app: &AppHandle) -> Result<(), String> {
    let snapshot = with_registry(app, |registry| Ok(registry.snapshot()))?;
    let host = app
        .get_window(HOST)
        .ok_or_else(|| "标签页主窗口已经关闭".to_string())?;
    let size = host.inner_size().map_err(|error| error.to_string())?;
    let scale = host.scale_factor().map_err(|error| error.to_string())?;
    let strip_height = ((STRIP_HEIGHT * scale).round() as u32).min(size.height);
    if let Some(shell) = app.get_webview(SHELL) {
        shell
            .set_bounds(Rect {
                position: PhysicalPosition::new(0, 0).into(),
                size: PhysicalSize::new(size.width, strip_height).into(),
            })
            .map_err(|error| error.to_string())?;
        shell.show().map_err(|error| error.to_string())?;
    }
    let bounds = Rect {
        position: PhysicalPosition::new(0, strip_height as i32).into(),
        size: PhysicalSize::new(size.width, size.height.saturating_sub(strip_height)).into(),
    };
    // A reserved entry may not have a child yet during reentrant creation.
    // Skip it until the final layout rather than treating it as a stale tab.
    for tab in &snapshot.tabs {
        if let Some(view) = app.get_webview(&tab.id) {
            view.set_bounds(bounds).map_err(|error| error.to_string())?;
            if tab.id != snapshot.active_id {
                view.hide().map_err(|error| error.to_string())?;
            }
        }
    }
    if let Some(active) = app.get_webview(&snapshot.active_id) {
        active.show().map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn layout(_app: &AppHandle) -> Result<(), String> {
    Err("标签页模式仅支持 Windows WebView2".into())
}

fn focus_active(app: &AppHandle) -> Result<(), String> {
    let id = with_registry(app, |registry| Ok(registry.active_id.clone()))?;
    app.get_webview(&id)
        .ok_or_else(|| "活动页面已经关闭".to_string())?
        .set_focus()
        .map_err(|error| error.to_string())
}

#[cfg(windows)]
fn rollback(app: &AppHandle, id: &str, previous: &str) {
    let _ = with_registry(app, |registry| {
        registry.remove(id)?;
        if registry.tabs.iter().any(|tab| tab.id == previous) {
            registry.select(previous)?;
        }
        Ok(())
    });
}

#[cfg(windows)]
pub fn create_native_tab(
    app: &AppHandle,
    opener_label: &str,
    environment: ICoreWebView2Environment,
) -> Result<Webview, String> {
    let (id, previous) = with_registry(app, |registry| {
        let previous = registry.active_id.clone();
        let id = registry.reserve(opener_label)?;
        Ok((id, previous))
    })?;
    let build = (|| -> Result<Webview, String> {
        let host = app
            .get_window(HOST)
            .ok_or_else(|| "标签页主窗口已经关闭".to_string())?;
        let size = host.inner_size().map_err(|error| error.to_string())?;
        let blank = Url::parse("about:blank").map_err(|error| error.to_string())?;
        host.add_child(
            content_builder(
                WebviewBuilder::new(id.clone(), WebviewUrl::External(blank))
                    .with_environment(environment),
            ),
            PhysicalPosition::new(0, 0),
            size,
        )
        .map_err(|error| error.to_string())
    })();
    let view = match build {
        Ok(view) => view,
        Err(error) => {
            rollback(app, &id, &previous);
            if let Some(view) = app.get_webview(&id) {
                crate::native_popup::uninstall(&view);
                let _ = view.close();
            }
            let _ = layout(app);
            return Err(error);
        }
    };
    let activate = (|| -> Result<(), String> {
        crate::native_popup::install(&view)?;
        with_registry(app, |registry| registry.select(&id))?;
        layout(app)
    })();
    if let Err(error) = activate {
        rollback(app, &id, &previous);
        crate::native_popup::uninstall(&view);
        let _ = view.close();
        let _ = layout(app);
        return Err(error);
    }
    // Focus is not a condition for attaching the pending native popup.
    // Failure must not discard an otherwise valid popup transaction.
    if let Err(error) = focus_active(app) {
        report_error(app, error);
    }
    Ok(view)
}

#[cfg(windows)]
fn close_tab(app: &AppHandle, id: &str, focus_content: bool) -> Result<(), String> {
    with_registry(app, |registry| registry.remove(id))?;
    let close_result = if let Some(view) = app.get_webview(id) {
        crate::native_popup::uninstall(&view);
        view.close().map_err(|error| error.to_string())
    } else {
        Ok(())
    };
    let layout_result = layout(app);
    close_result.and(layout_result)?;
    if focus_content {
        focus_active(app)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn close_tab(_app: &AppHandle, _id: &str, _focus_content: bool) -> Result<(), String> {
    Err("标签页模式仅支持 Windows WebView2".into())
}

pub fn native_close(app: &AppHandle, label: &str) {
    let result = if label == HOME {
        #[cfg(windows)]
        uninstall_content(app);
        app.get_window(HOST)
            .map(|host| host.close().map_err(|error| error.to_string()))
            .unwrap_or(Ok(()))
    } else {
        let was_active =
            with_registry(app, |registry| Ok(registry.active_id == label)).unwrap_or(false);
        close_tab(app, label, was_active)
    };
    if let Err(error) = result {
        report_error(app, error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_whitelist_accepts_only_the_local_tab_document() {
        for address in [
            "http://tauri.localhost/tabs.html",
            "https://tauri.localhost/tabs.html",
            "tauri://localhost/tabs.html",
        ] {
            let url = Url::parse(address).unwrap();
            assert!(shell_url_allowed(&url), "{address}");
            assert!(shell_caller_allowed("shell", &url), "{address}");
            assert!(!shell_caller_allowed("tab-home", &url), "{address}");
            assert!(!shell_caller_allowed("tab-1", &url), "{address}");
        }
    }

    #[test]
    fn remote_or_modified_documents_cannot_become_the_command_shell() {
        for address in [
            "https://example.com/tabs.html",
            "https://tauri.localhost.example.com/tabs.html",
            "https://sub.tauri.localhost/tabs.html",
            "http://localhost/tabs.html",
            "tauri://tauri.localhost/tabs.html",
            "tauri://remote/tabs.html",
            "http://tauri.localhost:4173/tabs.html",
            "https://user@tauri.localhost/tabs.html",
            "https://user:secret@tauri.localhost/tabs.html",
            "http://tauri.localhost/index.html",
            "http://tauri.localhost/tabs.html/",
            "http://tauri.localhost/tabs.html?redirect=https://example.com",
            "http://tauri.localhost/tabs.html#external",
            "file:///tabs.html",
            "about:blank",
            "javascript:alert(1)",
        ] {
            let url = Url::parse(address).unwrap();
            assert!(!shell_url_allowed(&url), "{address}");
            assert!(!shell_caller_allowed("shell", &url), "{address}");
        }
    }
}
