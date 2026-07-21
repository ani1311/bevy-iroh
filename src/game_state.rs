use bevy::prelude::*;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    InGame,
}

#[derive(Resource, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ConnectionStatus {
    #[default]
    Idle,
    Created,
    Failed(String),
}
