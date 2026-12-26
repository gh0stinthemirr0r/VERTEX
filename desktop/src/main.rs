//! VERTEX as a program with its own window.
//!
//! Everything it does is in `vertex-core`. This only brings the two together,
//! and asks the system for what only the system has: the window itself,
//! dialogs and the file manager.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod start;

use commands::Audience;
use start::Start;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;
use tauri::{Manager, RunEvent, Url, WebviewWindowBuilder};
use tauri_plugin_window_state::StateFlags;
use vertex_core::{App, Keys};

/// The engines allocate a lot, on every processor at once.
#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let here = std::env::current_dir().unwrap_or_default();
    let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned());
    match run(Start::read(args, &here)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            say(&e);
            ExitCode::FAILURE
        }
    }
}

/// Tells why there is no window.
fn say(problem: &str) {
    tracing::error!("{problem}");
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("VERTEX cannot start")
        .set_description(problem)
        .show();
}

fn run(given: Start) -> Result<(), String> {
    let folder = match given.folder {
        Some(f) => f,
        None => vertex_core::data_folder().map_err(|f| f.message)?,
    };
    // Should this fail, opening the data says why.
    let _ = vertex_core::private_folder(&folder);
    let mut log = start::log_into(&folder.join("logs"));
    let window = StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED;
    let place = folder.join("window.json").to_string_lossy().into_owned();
    let app = tauri::Builder::default()
        // This comes first, so that a second start ends before it touches anything.
        .plugin(tauri_plugin_single_instance::init(|app, args, from| {
            let given = Start::read(args.into_iter().skip(1), Path::new(&from));
            commands::open(app, given.files);
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new().with_filename(place).with_state_flags(window).build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Audience::new(given.files))
        .invoke_handler(tauri::generate_handler![
            commands::rpc,
            commands::listen,
            commands::save_text,
            commands::reveal,
            commands::restart
        ])
        .setup(move |app| {
            // An error returned from here would end in a panic.
            if let Err(e) = begin(app, &folder) {
                say(&e);
                std::process::exit(1);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|e| e.to_string())?;
    app.run(move |app, event| {
        if let RunEvent::Exit = event {
            if let Some(core) = app.try_state::<Arc<App>>() {
                core.close();
            }
            // Writes what is still in memory. The process ends without a return.
            log.take();
        }
    });
    Ok(())
}

/// Opens the data and the window.
fn begin(app: &tauri::App, folder: &Path) -> Result<(), String> {
    // After a restart, the one before may still be closing.
    let core = App::open_within(folder, Keys::System, Duration::from_secs(5)).map_err(|f| f.message)?;
    {
        let runtime = tauri::async_runtime::handle();
        let _within = runtime.inner().enter();
        core.start();
    }
    app.manage(core);

    let config = app.config();
    let Some(main) = config.app.windows.first() else {
        return Err("The settings of the window are missing".to_owned());
    };
    let builder = WebviewWindowBuilder::from_config(app.handle(), main).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let builder = builder.decorations(true).title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    let dev = config.build.dev_url.clone().filter(|_| tauri::is_dev());
    let window = builder
        .data_directory(folder.join("window"))
        .on_navigation(move |url| own(url, dev.as_ref()))
        .build()
        .map_err(|e| e.to_string())?;

    // The page shows the window once it has something to show. Should it not
    // get that far, an empty window still tells more than none.
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(6)).await;
        if !window.is_visible().unwrap_or(true) {
            tracing::warn!("the interface has not started in time");
            commands::show(&window);
        }
    });
    Ok(())
}

/// Whether an address belongs to the program. The window goes nowhere else.
fn own(url: &Url, dev: Option<&Url>) -> bool {
    url.scheme() == "tauri"
        || (url.scheme().starts_with("http") && url.host_str() == Some("tauri.localhost"))
        || dev.is_some_and(|d| d.origin() == url.origin())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_window_stays_at_home() {
        let dev: Url = "http://localhost:5199".parse().unwrap();
        let goes = |url: &str, dev: Option<&Url>| own(&url.parse().unwrap(), dev);
        assert!(goes("http://tauri.localhost/index.html", None));
        assert!(goes("tauri://localhost/", None));
        assert!(goes("http://localhost:5199/#/policy", Some(&dev)));
        for away in [
            "http://localhost:5199/",
            "https://example.com/",
            "https://tauri.localhost.example.com/",
            "file:///C:/Windows/win.ini",
            "data:text/html,x",
        ] {
            assert!(!goes(away, None), "{away}");
        }
        assert!(!goes("http://localhost:80/", Some(&dev)));
    }
}
