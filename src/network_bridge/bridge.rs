use bevy::prelude::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::network_bridge::{FromBevyToIrohEvent, FromIrohToBevyEvent};

#[derive(Resource)]
pub struct NetworkBridge {
    pub to_network: UnboundedSender<FromBevyToIrohEvent>,
    pub from_network: UnboundedReceiver<FromIrohToBevyEvent>,
}
