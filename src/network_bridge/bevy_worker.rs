use bevy::prelude::*;

use crate::{
    bevy::{ConnectionStatus, GameState, Peer, RemotePlayers, SessionInfo, User, send_add},
    network_bridge::{FromIrohToBevyEvent, MessaageWithIdentity, Message, NetworkBridge},
};

pub fn bevy_event_reciever(
    mut network_bridge: ResMut<NetworkBridge>,
    mut session: ResMut<SessionInfo>,
    local_user: Query<(&Transform, &User)>,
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
            Err(_e) => break,
        }
    }
}

fn handle_message(
    message: MessaageWithIdentity,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    commands: &mut Commands,
    players: &mut ResMut<RemotePlayers>,
) {
    let caller = message.identity;

    match message.message {
        Message::Add(p, c) => {
            if players.entities.contains_key(&caller) {
                return;
            }
            let circle = meshes.add(Circle::new(10.0));
            let entity = commands
                .spawn((
                    Peer {
                        endpoint_id: caller.clone(),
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
    };
}
