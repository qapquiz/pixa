use bevy::prelude::*;

#[derive(Component)]
struct Person;

#[derive(Component)]
struct Name(String);

#[derive(Component)]
struct Position {
    x: f32,
    y: f32,
}

fn print_position_system(query: Query<&Position>) {
    for position in &query {
        println!("position: {} {}", position.x, position.y);
    }
}

fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("John".to_string())));
    commands.spawn((Person, Name("Jane".to_string())));
    commands.spawn((Person, Name("James".to_string())));
}

fn greet(query: Query<&Name, With<Person>>) {
    for name in &query {
        println!("hello {}!", name.0)
    }
}

fn update_pepole(mut query: Query<&mut Name, With<Person>>) {
    for mut name in &mut query {
        if name.0 == "John" {
            name.0 = "Fuck".to_string();
            break;
        }
    }
}

// world - stores all of our game's data
// schedule - holds the systems that operate on this data (and the order)
// runner - interprets the schedule to control broad execution strategy
fn main() {
    App::new()
        .add_systems(Startup, print_position_system)
        .add_systems(Startup, add_people)
        .add_systems(Update, (update_pepole, greet).chain())
        .run();
}
