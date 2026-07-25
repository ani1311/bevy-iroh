use std::{fmt, str::FromStr};

use anyhow::Result;
use iroh::EndpointAddr;
use iroh_gossip::TopicId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ticket {
    pub topic_id: TopicId,
    pub bootstrap_peer: EndpointAddr,
}

impl FromStr for Ticket {
    type Err = anyhow::Error;

    fn from_str(ticket_str: &str) -> Result<Self, Self::Err> {
        let data = data_encoding::BASE32_NOPAD
            .decode(ticket_str.trim().to_ascii_uppercase().as_bytes())?;
        Self::from_bytes(&data)
    }
}

impl fmt::Display for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = self.to_bytes();
        let text = data_encoding::BASE32_NOPAD.encode(&bytes);
        f.write_str(&text.to_ascii_lowercase())
    }
}

impl Ticket {
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("Failed to seralize ticket")
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).map_err(Into::into)
    }
}
