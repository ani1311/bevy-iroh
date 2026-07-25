use anyhow::Result;
use bevy::{color::Color, math::Vec2};
use iroh::EndpointId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IrohMessage {
    pub sender: EndpointId,
    message: Message,
    nonce: [u8; 16],
}

pub enum GossipEvent {
    PeerConnected(EndpointId),
    PeerDisconnected(EndpointId),
    Message(IrohMessage),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Message {
    Add(Vec2, Color),
    SendPosition(Vec2),
    Empty,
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

    pub fn into_message(self) -> Message {
        self.message
    }

    pub fn to_vec(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("message seralization failed")
    }
}
