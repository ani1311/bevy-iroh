use bevy::prelude::*;

use crate::{
    bevy::User,
    network_bridge::{FromBevyToIrohEvent, Message, NetworkBridge},
};

pub fn broadcast_add(query: Query<(&Transform, &User)>, network_bridge: ResMut<NetworkBridge>) {
    let Ok((transform, user)) = query.single() else {
        println!("Value not found");
        return;
    };
    send_add(transform, user, &network_bridge);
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
        .send(FromBevyToIrohEvent::Send(msg))
    {
        eprintln!("Failed to send pos {e}")
    }
}

pub fn send_add(transform: &Transform, user: &User, network_bridge: &NetworkBridge) {
    let msg = Message::Add(transform.translation.truncate(), user.color);
    if let Err(e) = network_bridge
        .to_network
        .send(FromBevyToIrohEvent::Send(msg))
    {
        eprintln!("Failed to send  dd{e}")
    }
}
