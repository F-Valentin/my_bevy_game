mod player;

use bevy::prelude::*;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::WHITE)) // We have updated the bg color to white
        .add_plugins(DefaultPlugins.set(AssetPlugin {
            file_path: "src/assets".into(),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, player::move_player)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
