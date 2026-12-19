// The spike: a window on a page whose address is typed in at run time, a tray, and the two commands the design
// gives that page (notify, front). docs/proofs.md says what each part proves.
use std::sync::Mutex;
use std::time::Duration;

use tauri::ipc::CapabilityBuilder;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, Url, WindowEvent};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_updater::UpdaterExt;

/// The origins a capability was added for, so each is added once.
#[derive(Default)]
struct Origins(Mutex<Vec<String>>);

/// The origin the window was last sent to: the updater asks it for /app/latest.json.
#[derive(Default)]
struct Current(Mutex<Option<String>>);

fn main_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("main").ok_or_else(|| "no main window".to_string())
}

/// From the app's own page: send the window to `address`, and allow that one origin exactly `notify` and `front`.
#[tauri::command]
fn go(app: AppHandle, address: String) -> Result<String, String> {
    let url = Url::parse(&address).map_err(|e| format!("not an address: {e}"))?;
    let origin = url.origin().ascii_serialization();
    if origin == "null" {
        return Err("the address has no origin".into());
    }
    {
        let mut done = app.state::<Origins>().inner().0.lock().unwrap();
        if !done.contains(&origin) {
            let id = format!("remote-{}", done.len() + 1);
            app.add_capability(
                CapabilityBuilder::new(id)
                    .remote(format!("{origin}/*"))
                    .window("main")
                    .permission("allow-notify")
                    .permission("allow-front"),
            )
            .map_err(|e| format!("capability refused: {e}"))?;
            done.push(origin.clone());
        }
    }
    *app.state::<Current>().inner().0.lock().unwrap() = Some(origin.clone());
    main_window(&app)?.navigate(url).map_err(|e| e.to_string())?;
    Ok(format!("allowed notify and front for {origin}"))
}

/// A toast whose click brings the window up and tells the page (proof 4). The plugin's toast gives no click on
/// Windows, so the toast is the app's own: WinRT with an activation handler on Windows, a "default" action on Linux.
#[tauri::command]
fn notify(app: AppHandle, title: String, body: String, drawing: Option<String>) -> Result<String, String> {
    let drawing = drawing.unwrap_or_default();
    toast(&app, &title, &body, &drawing)?;
    Ok(format!("toast shown (drawing {drawing}, own toast)"))
}

/// What a click on a toast does: the window shown and focused, and a line in the page's log.
fn clicked(app: &AppHandle, drawing: &str, how: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        let msg = format!("toast clicked ({how}), drawing {drawing}");
        let _ = w.eval(&format!("typeof log === 'function' && log({})", serde_json::to_string(&msg).unwrap()));
        let _ = w.emit("sketches-open", serde_json::json!({ "drawing": drawing }));
    }
}

#[cfg(windows)]
fn toast(app: &AppHandle, title: &str, body: &str, drawing: &str) -> Result<(), String> {
    use tauri_winrt_notification::Toast;
    let a = app.clone();
    let d = drawing.to_string();
    Toast::new(&app.config().identifier)
        .title(title)
        .text1(body)
        .on_activated(move |action| {
            clicked(&a, &d, &format!("winrt, action {:?}", action));
            Ok(())
        })
        .show()
        .map_err(|e| e.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn toast(app: &AppHandle, title: &str, body: &str, drawing: &str) -> Result<(), String> {
    let handle = notify_rust::Notification::new()
        .summary(title)
        .body(body)
        .action("default", "Open")
        .show()
        .map_err(|e| e.to_string())?;
    let a = app.clone();
    let d = drawing.to_string();
    std::thread::spawn(move || {
        handle.wait_for_action(|action| {
            if action == "default" {
                clicked(&a, &d, "notify-rust default action");
            }
        });
    });
    Ok(())
}

#[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
fn toast(app: &AppHandle, title: &str, body: &str, _drawing: &str) -> Result<(), String> {
    app.notification().builder().title(title).body(body).show().map_err(|e| e.to_string())
}

/// To the front: shown, raised, focused. `ontop`: also put on top for 1.5 s and let go (the fallback when Windows
/// only flashes the taskbar button).
#[tauri::command]
fn front(app: AppHandle, drawing: Option<String>, ontop: Option<bool>) -> Result<String, String> {
    let w = main_window(&app)?;
    w.show().map_err(|e| e.to_string())?;
    let _ = w.unminimize();
    if ontop.unwrap_or(false) {
        let _ = w.set_always_on_top(true);
        let w2 = w.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1500));
            let _ = w2.set_always_on_top(false);
        });
    }
    w.set_focus().map_err(|e| e.to_string())?;
    if let Some(d) = drawing {
        let _ = w.emit("sketches-open", serde_json::json!({ "drawing": d }));
    }
    Ok(format!("front (ontop {})", ontop.unwrap_or(false)))
}

/// The updater, its address given at run time: <origin>/app/latest.json, or `endpoint` when given.
async fn check_update(app: AppHandle, endpoint: Option<String>) -> Result<String, String> {
    let endpoint = match endpoint {
        Some(e) if !e.is_empty() => e,
        _ => {
            let origin = app.state::<Current>().inner().0.lock().unwrap().clone();
            format!("{}/app/latest.json", origin.ok_or("no address yet")?)
        }
    };
    let url = Url::parse(&endpoint).map_err(|e| e.to_string())?;
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    match updater.check().await.map_err(|e| e.to_string())? {
        None => Ok(format!("no update at {endpoint} (this is {})", app.package_info().version)),
        Some(u) => {
            let v = u.version.clone();
            u.download_and_install(|_, _| {}, || {})
                .await
                .map_err(|e| e.to_string())?;
            app.restart();
            #[allow(unreachable_code)]
            Ok(format!("installed {v}"))
        }
    }
}

#[tauri::command]
async fn update(app: AppHandle, endpoint: Option<String>) -> Result<String, String> {
    check_update(app, endpoint).await
}

fn tell(app: &AppHandle, body: String) {
    let _ = app.notification().builder().title("Sketch spike").body(body).show();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .manage(Origins::default())
        .manage(Current::default())
        .invoke_handler(tauri::generate_handler![go, notify, front, update])
        .on_window_event(|window, event| {
            // Closing hides to the tray; the tray's "Quit" ends the app
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .setup(|app| {
            let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let upd = MenuItem::with_id(app, "update", "Check for an update", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &upd, &quit])?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("an icon"))
                .tooltip("Sketch spike")
                .menu(&menu)
                .on_menu_event(|app, ev| match ev.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "update" => {
                        let a = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let r = check_update(a.clone(), None).await;
                            tell(&a, r.unwrap_or_else(|e| format!("update failed: {e}")));
                        });
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the spike");
}
