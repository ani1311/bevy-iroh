use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    text::{EditableText, TextCursorStyle},
};

use crate::{
    game_state::{ConnectionStatus, GameState},
    network::{self, NetworkBridge, Ticket},
};

#[derive(Component)]
pub struct TicketInput;

#[derive(Component)]
pub enum MenuAction {
    Create,
    Join,
}

pub fn setup(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(GameState::MainMenu),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(20),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("p2p Multiplayer"),
                TextFont {
                    font_size: FontSize::Px(48.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent
                .spawn((
                    MenuAction::Create,
                    Button,
                    Node {
                        width: px(240),
                        height: px(65),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.4, 0.75)),
                ))
                .with_child((
                    Text::new("Create"),
                    TextFont {
                        font_size: FontSize::Px(28.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

            parent
                .spawn((
                    MenuAction::Join,
                    Button,
                    Node {
                        width: px(240),
                        height: px(65),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.4, 0.75)),
                ))
                .with_child((
                    Text::new("Join"),
                    TextFont {
                        font_size: FontSize::Px(28.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

            parent.spawn((
                TicketInput,
                EditableText::default(),
                TextCursorStyle::default(),
                TextLayout::no_wrap(),
                TextColor(Color::BLACK),
                TabIndex(0),
                BackgroundColor(Color::WHITE),
                Node {
                    width: px(400),
                    padding: px(8).all(),
                    ..default()
                },
            ));
        });
}

pub fn handle_actions(
    buttons: Query<(&Interaction, &MenuAction), (Changed<Interaction>, With<Button>)>,
    ticket_input: Query<&EditableText, With<TicketInput>>,
    network_bridge: ResMut<NetworkBridge>,
    mut connection_state: ResMut<ConnectionStatus>,
) {
    for (interaction, action) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action {
            MenuAction::Create => create_game(&network_bridge, &mut connection_state),
            MenuAction::Join => join_game(&ticket_input, &mut connection_state, &network_bridge),
        }
    }
}

fn create_game(network_bridge: &ResMut<NetworkBridge>, connection_status: &mut ConnectionStatus) {
    if let Err(e) = network_bridge
        .as_ref()
        .to_network
        .send(network::FromBevyToIrohEvent::Create)
    {
        *connection_status = ConnectionStatus::Failed(format!("Failed to join: {}", e));
    }
}

fn join_game(
    ticket_input: &Query<&EditableText, With<TicketInput>>,
    connection_status: &mut ConnectionStatus,
    network_bridge: &ResMut<NetworkBridge>,
) {
    let Ok(input) = ticket_input.single() else {
        return;
    };

    if input.value().to_string().trim().is_empty() {
        *connection_status = ConnectionStatus::Failed("Ticket is empty".to_string());
    }

    let ticket = match input.value().to_string().parse::<Ticket>() {
        Ok(val) => val,
        Err(e) => {
            *connection_status = ConnectionStatus::Failed(format!("Failed to parse ticket: {}", e));
            return;
        }
    };

    if let Err(e) = network_bridge
        .as_ref()
        .to_network
        .send(network::FromBevyToIrohEvent::Join(ticket))
    {
        *connection_status = ConnectionStatus::Failed(format!("Failed to join: {}", e));
    }
}

pub fn cleanup() {}
