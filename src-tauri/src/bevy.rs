use bevy::prelude::*;

use crate::tauri_plugin::TauriPlugin;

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
        crate::command::register(tauri::Builder::default())
            .build(crate::generate_tauri_context())
            .expect("error while building tauri application")
    }));


    // No 3D scene is spawned: the visible UI is rendered by the React/Tauri
    // webview layer (loading menu + terminal), so Bevy just drives the surface.

    let _ = app.run();
}
