use bevy::{color::palettes::css::BLUE, prelude::*};

#[derive(Component)]
struct User;

fn main() {
    bevy::app::App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, startup)
        .add_systems(Update, update)
        .run();
}

fn startup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let circle = meshes.add(Circle::new(10.0));

    commands.spawn((
        User,
        Mesh2d(circle),
        MeshMaterial2d(materials.add(Color::from(BLUE))),
        Transform::default(),
    ));
}

fn update(mut query: Query<&mut Transform, With<User>>, keys: Res<ButtonInput<KeyCode>>) {
    let vel = 4.0;
    let Ok(mut transform) = query.single_mut() else {
        println!("Value not found");
        return;
    };

    for key in keys.get_pressed() {

        match key {
            KeyCode::ArrowLeft => {
                (*transform).translation.x -= vel;
            }
            KeyCode::ArrowRight => {
                (*transform).translation.x += vel;
            }
            KeyCode::ArrowUp => {
                (*transform).translation.y += vel;
            }
            KeyCode::ArrowDown => {
                (*transform).translation.y -= vel;
            }
            _ => {}
        }
    }
}
