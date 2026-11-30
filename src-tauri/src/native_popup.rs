//! Preserve WebView2's native popup transaction while placing its view in a tab.
//!
//! Do not also configure Tauri's `on_new_window`: its deferred response would
//! compete with this handler. Wry's default handler only sets Handled to true.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    sync::mpsc,
};

use tauri::{AppHandle, Manager, Webview};
use webview2_com::{
    take_pwstr,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2Deferral, ICoreWebView2Environment,
        ICoreWebView2NewWindowRequestedEventArgs,
    },
    NewWindowRequestedEventHandler, WindowCloseRequestedEventHandler,
};
use windows::core::PWSTR;

struct Subscription {
    core: ICoreWebView2,
    popup_token: i64,
    close_token: i64,
}

struct PendingPopup {
    args: ICoreWebView2NewWindowRequestedEventArgs,
    deferral: Option<ICoreWebView2Deferral>,
    environment: ICoreWebView2Environment,
    opener_label: String,
}

impl Drop for PendingPopup {
    fn drop(&mut self) {
        // Run on the WebView2 apartment, on success as well as every error path.
        // Taking the deferral makes completion exactly once.
        unsafe {
            let _ = self.args.SetHandled(true);
            if let Some(deferral) = self.deferral.take() {
                let _ = deferral.Complete();
            }
        }
    }
}

thread_local! {
    static NEXT_REQUEST: Cell<u64> = const { Cell::new(0) };
    static PENDING: RefCell<HashMap<u64, PendingPopup>> = RefCell::new(HashMap::new());
    static SUBSCRIPTIONS: RefCell<HashMap<String, Subscription>> = RefCell::new(HashMap::new());
}

fn next_request() -> u64 {
    NEXT_REQUEST.with(|next| {
        let id = next.get().wrapping_add(1);
        next.set(id);
        id
    })
}

/// Tauri executes run_on_main_thread inline when called on the UI thread.
/// Enqueue from another thread and join only that enqueue operation. Tao's
/// Windows proxy uses PostMessage + an unbounded channel; it does not wait for
/// the UI task. This ensures the COM event returns before the task is run and
/// lets enqueue failures release the deferral on the original UI apartment.
pub(crate) fn enqueue(app: &AppHandle, task: impl FnOnce() + Send + 'static) -> Result<(), String> {
    let app = app.clone();
    std::thread::Builder::new()
        .name("native-popup-dispatch".into())
        .spawn(move || {
            app.run_on_main_thread(task)
                .map_err(|error| error.to_string())
        })
        .map_err(|error| format!("Cannot queue popup operation: {error}"))?
        .join()
        .map_err(|_| "Popup dispatcher stopped unexpectedly".to_string())?
}

fn allowed_initial_url(args: &ICoreWebView2NewWindowRequestedEventArgs) -> bool {
    let mut uri = PWSTR::null();
    if unsafe { args.Uri(&mut uri) }.is_err() {
        return false;
    }
    let uri = take_pwstr(uri);
    if uri == "about:blank" {
        return true;
    }
    tauri::Url::parse(&uri)
        .map(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some())
        .unwrap_or(false)
}

fn process(app: &AppHandle, request_id: u64) {
    // Release the RefCell borrow before creating a WebView: WebView2 creation
    // pumps messages and can invoke other popup handlers.
    let Some(pending) = PENDING.with(|requests| requests.borrow_mut().remove(&request_id)) else {
        return;
    };
    let result = crate::tab_manager::create_native_tab(
        app,
        &pending.opener_label,
        pending.environment.clone(),
    )
    .and_then(|view| {
        let result = install(&view).and_then(|()| {
            let core = SUBSCRIPTIONS.with(|subscriptions| {
                subscriptions
                    .borrow()
                    .get(view.label())
                    .map(|subscription| subscription.core.clone())
            });
            let core = core.ok_or_else(|| "Popup native view is unavailable".to_string())?;
            unsafe { pending.args.SetNewWindow(&core) }
                .map_err(|error| format!("Cannot attach native popup: {error}"))
        });
        if result.is_err() {
            uninstall(&view);
            crate::tab_manager::native_close(app, view.label());
        }
        result
    });
    // Complete before reporting errors, since reporting may itself invoke UI.
    drop(pending);
    if let Err(error) = result {
        crate::tab_manager::report_error(app, error);
    }
}

fn subscribe(
    app: AppHandle,
    label: String,
    core: ICoreWebView2,
    environment: ICoreWebView2Environment,
) -> Result<(), String> {
    if SUBSCRIPTIONS.with(|subscriptions| subscriptions.borrow().contains_key(&label)) {
        return Ok(());
    }

    let popup_app = app.clone();
    let opener_label = label.clone();
    let mut popup_token = 0;
    unsafe {
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                if let Err(error) = args.SetHandled(true) {
                    crate::tab_manager::report_error(
                        &popup_app,
                        format!("Cannot handle native popup: {error}"),
                    );
                    return Ok(());
                }
                if !allowed_initial_url(&args) {
                    return Ok(());
                }
                let deferral = match args.GetDeferral() {
                    Ok(deferral) => deferral,
                    Err(error) => {
                        crate::tab_manager::report_error(
                            &popup_app,
                            format!("Cannot defer native popup: {error}"),
                        );
                        return Ok(());
                    }
                };
                let request_id = next_request();
                PENDING.with(|requests| {
                    requests.borrow_mut().insert(
                        request_id,
                        PendingPopup {
                            args,
                            deferral: Some(deferral),
                            environment: environment.clone(),
                            opener_label: opener_label.clone(),
                        },
                    );
                });
                let task_app = popup_app.clone();
                if let Err(error) = enqueue(&popup_app, move || process(&task_app, request_id)) {
                    let pending =
                        PENDING.with(|requests| requests.borrow_mut().remove(&request_id));
                    drop(pending);
                    crate::tab_manager::report_error(&popup_app, error);
                }
                Ok(())
            })),
            &mut popup_token,
        )
    }
    .map_err(|error| format!("Cannot register native popup handler: {error}"))?;

    let close_app = app;
    let close_label = label.clone();
    let mut close_token = 0;
    let close_result = unsafe {
        core.add_WindowCloseRequested(
            &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                // Wry destroys only the child container. Defer Tauri/COM cleanup
                // until the current native event has returned.
                let task_app = close_app.clone();
                let task_label = close_label.clone();
                if let Err(error) = enqueue(&close_app, move || {
                    crate::tab_manager::native_close(&task_app, &task_label);
                }) {
                    crate::tab_manager::report_error(&close_app, error);
                }
                Ok(())
            })),
            &mut close_token,
        )
    };
    if let Err(error) = close_result {
        let _ = unsafe { core.remove_NewWindowRequested(popup_token) };
        return Err(format!("Cannot register native close handler: {error}"));
    }
    SUBSCRIPTIONS.with(|subscriptions| {
        subscriptions.borrow_mut().insert(
            label,
            Subscription {
                core,
                popup_token,
                close_token,
            },
        );
    });
    Ok(())
}

/// Install hooks on the WebView2 apartment before navigating to remote content.
pub fn install(view: &Webview) -> Result<(), String> {
    let app = view.app_handle().clone();
    let label = view.label().to_string();
    let (sender, receiver) = mpsc::channel();
    view.with_webview(move |native| {
        let result = unsafe { native.controller().CoreWebView2() }
            .map_err(|error| format!("Cannot access native popup view: {error}"))
            .and_then(|core| subscribe(app, label, core, native.environment()));
        let _ = sender.send(result);
    })
    .map_err(|error| format!("Cannot access popup UI thread: {error}"))?;
    receiver
        .recv()
        .map_err(|_| "Popup hook installation was interrupted".to_string())?
}

/// Call before closing a tab, including all tabs when their host exits.
pub fn uninstall(view: &Webview) {
    let label = view.label().to_string();
    let _ = view.with_webview(move |_| {
        let subscription =
            SUBSCRIPTIONS.with(|subscriptions| subscriptions.borrow_mut().remove(&label));
        if let Some(subscription) = subscription {
            unsafe {
                let _ = subscription
                    .core
                    .remove_NewWindowRequested(subscription.popup_token);
                let _ = subscription
                    .core
                    .remove_WindowCloseRequested(subscription.close_token);
            }
        }
        let cancelled = PENDING.with(|requests| {
            let mut requests = requests.borrow_mut();
            let ids: Vec<_> = requests
                .iter()
                .filter_map(|(id, pending)| (pending.opener_label == label).then_some(*id))
                .collect();
            ids.into_iter()
                .filter_map(|id| requests.remove(&id))
                .collect::<Vec<_>>()
        });
        // Do not hold the pending-table borrow while completing native events.
        drop(cancelled);
    });
}
