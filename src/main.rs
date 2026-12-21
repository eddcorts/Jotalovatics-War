use avian2d::prelude::*;
use bevy::{
    prelude::*,
    remote::{http::RemoteHttpPlugin, RemotePlugin},
    window::WindowResolution,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

mod assets;
mod camera;
mod logging;
mod player;
mod scenery;
mod warrior;

const WINDOW_HEIGHT: f32 = 540.0;
const WINDOW_WIDTH: f32 = 960.0;
const HALF_WINDOW_HEIGHT: f32 = WINDOW_HEIGHT / 2.;
// const HALF_WINDOW_WIDTH: f32 = -WINDOW_WIDTH / 2.;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.3, 0.3, 0.5)))
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(
                            WINDOW_WIDTH as u32,
                            WINDOW_HEIGHT as u32,
                        ),
                        title: "Jotalovatics War".to_string(),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            EguiPlugin::default(),
            WorldInspectorPlugin::default(),
            PhysicsPlugins::default().with_length_unit(100.0),
            #[cfg(debug_assertions)]
            PhysicsDebugPlugin::default(),
            //
            RemotePlugin::default(),
            RemoteHttpPlugin::default(),
            //
            camera::CameraPlugin,
            warrior::WarriorPlugin,
            player::PlayerPlugin,
            scenery::SceneryPlugin,
            assets::AssetsPlugin,
        ))
        .run();
}
