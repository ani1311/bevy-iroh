use std::collections::HashMap;

use bevy::prelude::*;

use crate::network_bridge::{Identity, TicketString};

#[derive(Resource, Default)]
pub struct RemotePlayers {
    pub entities: HashMap<Identity, Entity>,
}

#[derive(Resource, Default)]
pub struct SessionInfo {
    pub ticket: Option<TicketString>,
}
