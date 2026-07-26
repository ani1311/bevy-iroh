use bevy::prelude::*;

use crate::{
    bevy::{
        game::copy_ticket_on_t,
        network_jobs::{broadcast_add, broadcast_position},
    },
    network_bridge::{NetworkBridge, bevy_event_reciever},
};

mod components;
mod game;
mod game_state;
mod main_menu;
mod network_jobs;
mod resources;

pub use components::*;
use game::setup;
pub use game_state::*;
pub use network_jobs::send_add;
pub use resources::*;

pub fn create_bevy_app(network_bridge: NetworkBridge) {
    bevy::app::App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(network_bridge)
        .init_state::<GameState>()
        .init_resource::<ConnectionStatus>()
        .init_resource::<RemotePlayers>()
        .init_resource::<SessionInfo>()
        .add_systems(Startup, setup_camera)
        .add_systems(OnEnter(GameState::MainMenu), main_menu::setup)
        .add_systems(OnExit(GameState::MainMenu), main_menu::cleanup)
        .add_systems(OnEnter(GameState::InGame), (setup, broadcast_add).chain())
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
