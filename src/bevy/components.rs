use bevy::prelude::*;

use crate::network_bridge::Identity;

#[derive(Component)]
pub struct User {
    pub color: Color,
}

#[derive(Component)]
pub struct Peer {
    pub endpoint_id: Identity,
}
