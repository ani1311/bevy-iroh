use bevy::prelude::*;
use rand::RngExt;

use crate::{game_state::GameState, network::SessionInfo};

#[derive(Component)]
pub struct User {
    pub color: Color,
}

pub fn setup(
    mut commands: Commands,
    session: ResMut<SessionInfo>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let circle = meshes.add(Circle::new(10.0));
    let color = create_random_color();

    commands.spawn((
        User { color: color },
        DespawnOnExit(GameState::InGame),
        Mesh2d(circle),
        MeshMaterial2d(materials.add(color)),
        Transform::default(),
    ));

    if let Some(_ticket) = &session.ticket {
        commands.spawn((
            DespawnOnExit(GameState::InGame),
            Text::new(format!("Press T to copy join ticket")),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
            Node {
                position_type: PositionType::Absolute,
                top: px(20),
                left: px(20),
                max_width: px(700),
                ..default()
            },
        ));
    }
}

fn create_random_color() -> Color {
    let mut rng = rand::rng();
    Color::linear_rgb(
        rng.random::<f32>(),
        rng.random::<f32>(),
        rng.random::<f32>(),
    )
}

pub fn copy_ticket_on_t(
    keys: Res<ButtonInput<KeyCode>>,
    session: Res<SessionInfo>,
    mut clipboard: ResMut<Clipboard>,
) {
    if !keys.just_pressed(KeyCode::KeyT) {
        return;
    }
    let Some(ticket) = &session.ticket else {
        return;
    };

    let ticket_text = ticket.to_string();

    match clipboard.set_text(ticket.to_string()) {
        Ok(()) => {
            println!("copied ticket: {ticket_text}");
        }
        Err(e) => {
            eprintln!("err: {e}");
        }
    };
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
            KeyCode::KeyT => {}
            _ => {}
        }
    }
}
