#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod cli;
mod core;
mod drivers;
mod hid;
mod model;
mod protocol;
mod ui;

use std::fs;
use std::io::Write;

use clap::Parser;
use gpui::{
    App, Bounds, QuitMode, SharedString, TitlebarOptions, WindowBounds, WindowOptions, prelude::*,
    px, size,
};

use crate::cli::{Cli, CliRunOutcome, dispatch};
use crate::core::paths::crash_log_path;
use crate::ui::app::OpenSharkApp;

fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let log_path = crash_log_path();
        if let Some(parent) = log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = writeln!(f, "--- OpenShark panic ---\n{info}\n");
        }
        default_hook(info);
    }));
}

fn launch_gui() {
    install_panic_hook();
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1120.), px(700.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(980.), px(640.))),
                app_id: Some("openshark".to_string()),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("OpenShark")),
                    appears_transparent: cfg!(any(target_os = "windows", target_os = "macos")),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |_window, cx| cx.new(OpenSharkApp::new))
                .expect("open OpenShark window");
            cx.activate(true);
        });
}

#[cfg(target_os = "windows")]
fn attach_parent_console_if_cli() {
    // When built with `windows_subsystem = "windows"`, double-clicking opens no CMD window.
    // If invoked with CLI arguments from an existing terminal, re-attach stdout/stderr cleanly.
    if std::env::args_os().len() > 1 {
        const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        unsafe {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    attach_parent_console_if_cli();

    let cli = Cli::parse();
    match dispatch(cli) {
        CliRunOutcome::LaunchGui => launch_gui(),
        CliRunOutcome::Handled(Ok(())) => {}
        CliRunOutcome::Handled(Err(err)) => {
            eprintln!("Error: {err}");
            std::process::exit(1);
        }
    }
}
