use std::collections::HashMap;

use bevy::prelude::*;
use iroh::EndpointId;

use crate::{
    game::User,
    game_state::{ConnectionStatus, GameState},
    network::{
        FromIrohToBevyEvent, NetworkBridge, Ticket,
        message::{IrohMessage, Message},
    },
};

#[derive(Resource, Default)]
pub struct SessionInfo {
    pub ticket: Option<Ticket>,
}

#[derive(Resource, Default)]
pub struct RemotePlayers {
    pub entities: HashMap<EndpointId, Entity>,
}

#[derive(Component)]
pub struct Peer {
    _endpoint_id: EndpointId,
}

pub fn bevy_event_reciever(
    mut network_bridge: ResMut<NetworkBridge>,
    local_user: Query<(&Transform, &User)>,
    mut session: ResMut<SessionInfo>,
    mut players: ResMut<RemotePlayers>,
    mut status: ResMut<ConnectionStatus>,
    mut game_state: ResMut<NextState<GameState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut commands: Commands,
) {
    loop {
        match network_bridge.from_network.try_recv() {
            Ok(FromIrohToBevyEvent::Created(t)) => {
                println!("Ticket: {t}");

                session.ticket = Some(t);
                *status = ConnectionStatus::Created;
                game_state.set(GameState::InGame);
            }
            Ok(FromIrohToBevyEvent::Joined) => {
                *status = ConnectionStatus::Created;
                game_state.set(GameState::InGame);
            }
            Ok(FromIrohToBevyEvent::Message(m)) => {
                handle_message(m, &mut meshes, &mut materials, &mut commands, &mut players);
            }
            Ok(FromIrohToBevyEvent::PeerJoined(_id)) => {
                if let Ok((transform, user)) = local_user.single() {
                    send_add(transform, user, &network_bridge);
                }
            }
            Ok(FromIrohToBevyEvent::PeerLeft(_id)) => {}
            Err(_e) => {
                break;
            }
        }
    }
}

fn handle_message(
    message: IrohMessage,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    commands: &mut Commands,
    players: &mut ResMut<RemotePlayers>,
) {
    let caller = message.sender;

    match message.into_message() {
        Message::Add(p, c) => {
            if players.entities.contains_key(&caller) {
                return;
            }
            let circle = meshes.add(Circle::new(10.0));
            let entity = commands
                .spawn((
                    Peer {
                        _endpoint_id: caller,
                    },
                    Mesh2d(circle),
                    MeshMaterial2d(materials.add(c)),
                    Transform::from_xyz(p.x, p.y, 0.0),
                ))
                .id();
            players.entities.insert(caller, entity);
        }
        Message::SendPosition(p) => {
            let Some(&entity) = players.entities.get(&caller) else {
                eprintln!("Entity now found, something is wrong");
                return;
            };

            commands
                .entity(entity)
                .insert(Transform::from_xyz(p.x, p.y, 0.0));
        }
        Message::Empty => {}
    };
}
pub fn broadcast_add(query: Query<(&Transform, &User)>, network_bridge: ResMut<NetworkBridge>) {
    let Ok((transform, user)) = query.single() else {
        println!("Value not found");
        return;
    };
    send_add(transform, user, &network_bridge);
}

fn send_add(transform: &Transform, user: &User, network_bridge: &NetworkBridge) {
    let msg = Message::Add(transform.translation.truncate(), user.color);
    if let Err(e) = network_bridge
        .to_network
        .send(super::FromBevyToIrohEvent::Send(msg))
    {
        eprintln!("Failed to send  dd{e}")
    }
}

pub fn broadcast_position(
    query: Query<&Transform, With<User>>,
    network_bridge: ResMut<NetworkBridge>,
) {
    let Ok(transform) = query.single() else {
        println!("Value not found");
        return;
    };

    let msg = Message::SendPosition(Vec2 {
        x: transform.translation.x,
        y: transform.translation.y,
    });
    if let Err(e) = network_bridge
        .to_network
        .send(super::FromBevyToIrohEvent::Send(msg))
    {
        eprintln!("Failed to send pos {e}")
    }
}

pub fn update_peer_position() {}
