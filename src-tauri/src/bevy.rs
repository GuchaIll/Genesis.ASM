use bevy::prelude::*;
use std::sync::atomic::Ordering;

use crate::tauri_plugin::{TauriPlugin, AVERAGE_FRAME_RATE};

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust-Bevy App!", name)
}
#[tauri::command]
pub fn get_average_frame_rate() -> usize {
    AVERAGE_FRAME_RATE.load(Ordering::Relaxed)
}

/// Process a line of text submitted from the terminal UI and return the
/// output to print back. Extend the match arms to add new commands.
#[tauri::command]
fn process_terminal_input(input: &str) -> String {
    let trimmed = input.trim();
    let cmd = trimmed.to_uppercase();
    match cmd.as_str() {
        "" => String::new(),
        "HELP" => "AVAILABLE: HELP, STATUS, FPS, CLEAR, ECHO <TEXT>".to_string(),
        "LS" => "ERROR: LS: No such file or directory".to_string(),
        "CD" => "ERROR: CD: No such file or directory".to_string(),
        "CLEAR" => "".to_string(),
        "STATUS" => "CPU 6B02 @ 1.4MHZ - STATE ACTIVE - ACIA OK".to_string(),
        "FPS" => format!(
            "FRAME RATE: {} FPS",
            AVERAGE_FRAME_RATE.load(Ordering::Relaxed)
        ),
        _ if cmd.starts_with("ECHO ") => trimmed[5..].to_string(),
        _ => format!("?UNKNOWN COMMAND: {}", cmd),
    }
}


// This function is called from the main thread to setup the Bevy app
pub fn setup_bevy() {
    // Configure Bevy to use the existing surface
    let mut app: App = App::new();
    app.insert_resource(ClearColor(Color::srgb_u8(0, 0, 0)));
    app.add_plugins((
        bevy::app::PanicHandlerPlugin::default(),
        bevy::log::LogPlugin::default(),
        bevy::core::TaskPoolPlugin::default(),
        bevy::core::TypeRegistrationPlugin::default(),
        bevy::core::FrameCountPlugin::default(),
        bevy::time::TimePlugin::default(),
        bevy::transform::TransformPlugin::default(),
        bevy::hierarchy::HierarchyPlugin::default(),
        bevy::diagnostic::DiagnosticsPlugin::default(),
        bevy::input::InputPlugin::default(),
        
    ));
    app.add_plugins(WindowPlugin {
        primary_window: Some(Window::default()),
        ..default()
    });
    app.add_plugins((
        bevy::a11y::AccessibilityPlugin::default(),
        bevy::asset::AssetPlugin::default(),
        bevy::scene::ScenePlugin::default(),
    ));

    // create tauri app
    app.add_plugins(TauriPlugin::new(|| {
        tauri::Builder::default()
            .invoke_handler(tauri::generate_handler![
                greet,
                get_average_frame_rate,
                process_terminal_input
            ])
            .build(crate::generate_tauri_context())
            .expect("error while building tauri application")
    }));


    // No 3D scene is spawned: the visible UI is rendered by the React/Tauri
    // webview layer (loading menu + terminal), so Bevy just drives the surface.

    let _ = app.run();
}
