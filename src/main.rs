use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode, WindowResolution};

#[derive(Component)]
struct Person;

#[derive(Component)]
struct Name(String);

fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("Elaina Proctor".to_string())));
    commands.spawn((Person, Name("Renzo Hume".to_string())));
    commands.spawn((Person, Name("Zayna Nieves".to_string())));
}

#[derive(Resource)]
struct GreetTimer(Timer);

fn greet_people(time: Res<Time>, mut timer: ResMut<GreetTimer>, query: Query<&Name, With<Person>>) {
    if timer.0.tick(time.delta()).just_finished() {
        for name in &query {
            println!("hello {}!", name.0);
        }
    }
}

fn update_people(mut query: Query<&mut Name, With<Person>>) {
    for mut name in &mut query {
        if name.0 == "Elaina Proctor" {
            name.0 = "Elaina Hume".to_string();
            break; // We don't need to change any other names.
        }
    }
}

pub struct HelloPlugin;

impl Plugin for HelloPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GreetTimer(Timer::from_seconds(2.0, TimerMode::Repeating)));
        app.add_systems(Startup, add_people);
        app.add_systems(Update, (update_people, greet_people).chain());
    }
}

// FullScreen
fn change_window_mode(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    // Query returns one window typically.
    for mut window in windows.iter_mut() {
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);

        let scale_factor_override = window.resolution.scale_factor_override();

        println!("scale_factor_override: {:?}", scale_factor_override.xor(Some(1.0)));

        window
            .resolution
            .set_scale_factor_override(scale_factor_override.xor(Some(1.0)));

        window.title = String::from("My Bevy Game");

        println!("Is Window resizable: {}", window.resizable);
    }

    println!("change_window_mode has finished.")
}

fn main() {
    App::new()
        .add_systems(Startup, change_window_mode)
        .add_plugins(DefaultPlugins)
        .add_plugins(HelloPlugin)
        .run();
}
