use std::str::FromStr;

use bevy::prelude::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::game_state::{ConnectionStatus, GameState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {}

impl FromStr for Ticket {
    type Err = anyhow::Error;

    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        Ok(Ticket {})
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkCommand {
    Create,
    Join(Ticket),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetworkEvent {
    Connected,
}

#[derive(Resource)]
pub struct NetworkBridge {
    pub to_network: UnboundedSender<NetworkCommand>,
    from_network: UnboundedReceiver<NetworkEvent>,
}

pub fn setup_network(mut commands: Commands) {
    let (to_network_tx, from_bevy_rx) = unbounded_channel::<NetworkCommand>();
    let (to_bevy_tx, from_network_rx) = unbounded_channel::<NetworkEvent>();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("failed to create tokio runtime");
        runtime.block_on(network_worker(from_bevy_rx, to_bevy_tx));
    });

    commands.insert_resource(NetworkBridge {
        to_network: to_network_tx,
        from_network: from_network_rx,
    });
}

async fn network_worker(
    mut from_bevy: UnboundedReceiver<NetworkCommand>,
    to_bevy: UnboundedSender<NetworkEvent>,
) {
    while let Some(command) = from_bevy.recv().await {
        match command {
            NetworkCommand::Create => {
                if let Err(e) = to_bevy.send(NetworkEvent::Connected) {
                    println!(
                        "Failed to send connected to Bevy, this is not expected: {}",
                        e
                    );
                }
            }
            NetworkCommand::Join(_ticket) => {
                if let Err(e) = to_bevy.send(NetworkEvent::Connected) {
                    println!(
                        "Failed to send connected to Bevy, this is not expected: {}",
                        e
                    );
                }
            }
        }
    }
}

pub fn bevy_event_reciever(
    mut network_bridge: ResMut<NetworkBridge>,
    mut status: ResMut<ConnectionStatus>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    loop {
        match network_bridge.from_network.try_recv() {
            Ok(NetworkEvent::Connected) => {
                *status = ConnectionStatus::Created;
                game_state.set(GameState::InGame);
            }
            Err(_e) => {
                break;
            }
        }
    }
}
