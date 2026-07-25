use bevy::prelude::*;
use bevy_iroh::{
    game::{self, copy_ticket_on_t},
    game_state::{ConnectionStatus, GameState},
    main_menu,
    network::{RemotePlayers, SessionInfo, bevy_event_reciever, broadcast_position},
};

fn main() {
    bevy::app::App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .init_resource::<ConnectionStatus>()
        .init_resource::<SessionInfo>()
        .init_resource::<RemotePlayers>()
        .add_systems(Startup, (setup_camera, bevy_iroh::network::setup_network))
        .add_systems(OnEnter(GameState::MainMenu), main_menu::setup)
        .add_systems(OnExit(GameState::MainMenu), main_menu::cleanup)
        .add_systems(
            OnEnter(GameState::InGame),
            (game::setup, bevy_iroh::network::broadcast_add).chain(),
        )
        .add_systems(
            Update,
            (
                main_menu::handle_actions.run_if(in_state(GameState::MainMenu)),
                game::update.run_if(in_state(GameState::InGame)),
                bevy_event_reciever,
                copy_ticket_on_t,
                broadcast_position.run_if(in_state(GameState::InGame)),
            ),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
