use anyhow::Result;
use iroh::EndpointId;
use serde::{Deserialize, Serialize};

use crate::network_bridge::{MessaageWithIdentity, Message};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrohMessage {
    pub sender: EndpointId,
    pub message: Message,
    nonce: [u8; 16],
}

pub enum GossipEvent {
    PeerConnected(EndpointId),
    PeerDisconnected(EndpointId),
    Message(MessaageWithIdentity),
}

impl IrohMessage {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).map_err(Into::into)
    }

    pub fn new(sender: EndpointId, message: Message) -> Self {
        Self {
            sender: sender,
            message,
            nonce: rand::random(),
        }
    }

    pub fn to_vec(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("message seralization failed")
    }
}
