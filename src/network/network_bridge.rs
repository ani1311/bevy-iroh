use anyhow::bail;
use bevy::prelude::*;
use iroh::EndpointId;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::network::{
    iroh::GossipNetwork,
    iroh_ticket::Ticket,
    message::{GossipEvent, IrohMessage, Message},
};

#[derive(Debug, Clone)]
pub enum FromBevyToIrohEvent {
    Create,
    Join(Ticket),
    Send(Message),
}

#[derive(Debug, Clone)]
pub enum FromIrohToBevyEvent {
    Created(Ticket),
    Joined,
    PeerJoined(EndpointId),
    PeerLeft(EndpointId),
    Message(IrohMessage),
}

#[derive(Resource)]
pub struct NetworkBridge {
    pub to_network: UnboundedSender<FromBevyToIrohEvent>,
    pub from_network: UnboundedReceiver<FromIrohToBevyEvent>,
}

pub fn setup_network(mut commands: Commands) {
    let (to_network_tx, from_bevy_rx) = unbounded_channel::<FromBevyToIrohEvent>();
    let (to_bevy_tx, from_network_rx) = unbounded_channel::<FromIrohToBevyEvent>();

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
    mut from_bevy: UnboundedReceiver<FromBevyToIrohEvent>,
    to_bevy: UnboundedSender<FromIrohToBevyEvent>,
) {
    let mut gossip_network = match establish_connection(&mut from_bevy, &to_bevy).await {
        Ok(network) => network,
        Err(e) => {
            panic!("Failed to establish connection: {e}");
        }
    };

    loop {
        tokio::select! {
            Some(command) = from_bevy.recv() => {
                handle_bevy_message(&mut gossip_network,command).await;
            },
            Ok(message) = gossip_network.recv() => {
                handle_network_message(&to_bevy,message);
            }
        }
    }
}

async fn establish_connection(
    from_bevy: &mut UnboundedReceiver<FromBevyToIrohEvent>,
    to_bevy: &UnboundedSender<FromIrohToBevyEvent>,
) -> anyhow::Result<GossipNetwork> {
    let Some(command) = from_bevy.recv().await else {
        anyhow::bail!("Got empty event from bevy? this is weird")
    };

    let network = match command {
        FromBevyToIrohEvent::Create => {
            let network = GossipNetwork::create_network().await?;
            to_bevy.send(FromIrohToBevyEvent::Created(network.get_ticket()))?;
            network
        }
        FromBevyToIrohEvent::Join(ticket) => {
            let network = GossipNetwork::join_network(ticket).await?;
            to_bevy.send(FromIrohToBevyEvent::Joined)?;
            network
        }
        _ => {
            bail!("We should not be here")
        }
    };

    Ok(network)
}

async fn handle_bevy_message(network: &mut GossipNetwork, command: FromBevyToIrohEvent) {
    match command {
        FromBevyToIrohEvent::Send(m) => {
            if let Err(e) = network.send(m).await {
                eprintln!("Failed {}", e);
            }
        }
        FromBevyToIrohEvent::Create | FromBevyToIrohEvent::Join(_) => {}
    }
}

fn handle_network_message(to_bevy: &UnboundedSender<FromIrohToBevyEvent>, event: GossipEvent) {
    if let Err(e) = match event {
        GossipEvent::PeerConnected(id) => to_bevy.send(FromIrohToBevyEvent::PeerJoined(id)),
        GossipEvent::PeerDisconnected(id) => to_bevy.send(FromIrohToBevyEvent::PeerLeft(id)),
        GossipEvent::Message(m) => to_bevy.send(FromIrohToBevyEvent::Message(m)),
    } {
        eprint!("Failed to send message to bevy: {e}")
    }
}
