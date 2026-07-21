use bevy::{color::palettes::css::BLUE, prelude::*};

use crate::game_state::GameState;

#[derive(Component)]
pub struct User;

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let circle = meshes.add(Circle::new(10.0));

    commands.spawn((
        User,
        DespawnOnExit(GameState::InGame),
        Mesh2d(circle),
        MeshMaterial2d(materials.add(Color::from(BLUE))),
        Transform::default(),
    ));
}

pub fn update(
    mut query: Query<&mut Transform, With<User>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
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
            KeyCode::KeyQ => {
                game_state.set(GameState::MainMenu);
            }
            _ => {}
        }
    }
}
