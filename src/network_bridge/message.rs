use bevy::{color::Color, math::Vec2};
use iroh::EndpointId;
use serde::{Deserialize, Serialize};

pub type TicketString = String;

#[derive(Debug, Clone, Serialize, Deserialize, Eq, Hash, PartialEq)]
pub struct Identity(String);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FromBevyToIrohEvent {
    Create,
    Join(TicketString),
    Send(Message),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FromIrohToBevyEvent {
    Created(TicketString),
    Joined,
    PeerJoined(Identity),
    PeerLeft(Identity),
    Message(MessaageWithIdentity),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessaageWithIdentity {
    pub identity: Identity,
    pub message: Message,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    Add(Vec2, Color),
    SendPosition(Vec2),
}

impl From<EndpointId> for Identity {
    fn from(id: EndpointId) -> Self {
        Self(id.to_string())
    }
}
