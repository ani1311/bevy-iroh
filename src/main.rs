use bevy::prelude::*;

use crate::{
    game_state::{ConnectionStatus, GameState},
    network::bevy_event_reciever,
};

mod game;
mod game_state;
mod iroh;
mod main_menu;
mod network;

fn main() {
    bevy::app::App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .init_resource::<ConnectionStatus>()
        .add_systems(Startup, (setup_camera, network::setup_network))
        .add_systems(OnEnter(GameState::MainMenu), main_menu::setup)
        .add_systems(OnExit(GameState::MainMenu), main_menu::cleanup)
        .add_systems(OnEnter(GameState::InGame), game::setup)
        .add_systems(
            Update,
            (
                main_menu::handle_actions.run_if(in_state(GameState::MainMenu)),
                game::update.run_if(in_state(GameState::InGame)),
                bevy_event_reciever,
            ),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
