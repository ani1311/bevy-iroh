use anyhow::Result;
use anyhow::anyhow;
use futures_lite::StreamExt;
use iroh::EndpointId;
use iroh::{Endpoint, address_lookup::MemoryLookup, endpoint::presets, protocol::Router};
use iroh_gossip::api::Event;
use iroh_gossip::{
    Gossip, TopicId,
    api::{GossipReceiver, GossipSender},
};

use crate::network::message::GossipEvent;
use crate::network::{Ticket, message::IrohMessage};
use crate::network_bridge::MessaageWithIdentity;
use crate::network_bridge::Message;

pub struct GossipNetwork {
    local_id: EndpointId,
    pub gossip_sender: GossipSender,
    gossip_receiver: GossipReceiver,
    _router: Router,
    ticket: Ticket,
}

impl GossipNetwork {
    pub async fn create_network() -> Result<GossipNetwork> {
        let endpoint = Endpoint::bind(presets::N0).await?;
        endpoint.online().await;

        let gossip = Gossip::builder().spawn(endpoint.clone());

        let router = Router::builder(endpoint.clone())
            .accept(iroh_gossip::ALPN, gossip.clone())
            .spawn();

        let topic_id = TopicId::from_bytes([23u8; 32]);

        let bootstrap_peers = vec![];

        let (sender, receiver) = gossip.subscribe(topic_id, bootstrap_peers).await?.split();

        let ticket = Ticket {
            topic_id,
            bootstrap_peer: endpoint.addr(),
        };

        Ok(GossipNetwork {
            local_id: endpoint.id(),
            gossip_sender: sender,
            gossip_receiver: receiver,
            _router: router,
            ticket: ticket,
        })
    }

    pub async fn join_network(ticket: Ticket) -> Result<GossipNetwork> {
        let memory_lookup = MemoryLookup::new();
        memory_lookup.add_endpoint_info(ticket.bootstrap_peer.clone());

        let endpoint = Endpoint::builder(presets::N0)
            .address_lookup(memory_lookup)
            .bind()
            .await?;

        endpoint.online().await;

        let gossip = Gossip::builder().spawn(endpoint.clone());

        // The router must be running before trying to join the host.
        let router = Router::builder(endpoint.clone())
            .accept(iroh_gossip::ALPN, gossip.clone())
            .spawn();
        let bootstrap_peer_id = ticket.bootstrap_peer.id;

        let (sender, receiver) = gossip
            .subscribe_and_join(ticket.topic_id, vec![bootstrap_peer_id])
            .await?
            .split();

        Ok(GossipNetwork {
            local_id: endpoint.id(),
            gossip_sender: sender,
            gossip_receiver: receiver,
            _router: router,
            ticket,
        })
    }

    pub async fn recv(&mut self) -> Result<GossipEvent> {
        let event = self
            .gossip_receiver
            .next()
            .await
            .ok_or_else(|| anyhow!("gossip subscription closed"))??;

        match event {
            Event::Received(m) => {
                let im = IrohMessage::from_bytes(&m.content.as_ref())?;
                let message_with_identity = MessaageWithIdentity {
                    message: im.message,
                    identity: im.sender.into(),
                };
                return Ok(GossipEvent::Message(message_with_identity));
            }
            Event::NeighborUp(endpoint_id) => {
                println!("Gossip peer connected: {endpoint_id}");
                Ok(GossipEvent::PeerConnected(endpoint_id))
            }

            Event::NeighborDown(endpoint_id) => {
                println!("Gossip peer disconnected: {endpoint_id}");
                Ok(GossipEvent::PeerDisconnected(endpoint_id))
            }

            Event::Lagged => Box::pin(self.recv()).await,
        }
    }

    pub async fn send(&mut self, event: Message) -> Result<()> {
        let bytes = IrohMessage::new(self.local_id, event).to_vec();
        self.gossip_sender.broadcast(bytes.into()).await?;
        Ok(())
    }

    pub fn get_ticket(&self) -> Ticket {
        self.ticket.clone()
    }
}
