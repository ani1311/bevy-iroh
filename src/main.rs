use std::{env, str::FromStr, thread, time::Duration};

use anyhow::{Ok, Result};
use futures_lite::StreamExt;
use iroh::{Endpoint, EndpointId, endpoint::presets, protocol::Router};
use iroh_gossip::{
    Gossip, TopicId,
    api::{Event, GossipReceiver, GossipSender, GossipTopic},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    body: MessageBody,
    nonce: [u8; 16],
}

#[derive(Debug, Serialize, Deserialize)]
enum MessageBody {
    AboutMe { from: EndpointId, name: String },
    Message { from: EndpointId, text: String },
}

impl Message {
    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).map_err(Into::into)
    }

    pub fn new(body: MessageBody) -> Self {
        Self {
            body,
            nonce: rand::random(),
        }
    }

    pub fn to_vec(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("serde_json failed")
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    println!("args: {:#?}", args);

    let endpoint = Endpoint::builder(presets::N0).bind().await?;

    let gossip = Gossip::builder().spawn(endpoint.clone());

    let router = Router::builder(endpoint.clone())
        .accept(iroh_gossip::ALPN, gossip.clone())
        .spawn();

    let gossip_topic: GossipTopic;
    let topic_id: TopicId;

    if args.len() == 3 {
        let endpoint_id = EndpointId::from_str(args[1].as_str())?;
        topic_id = TopicId::from_str(args[2].as_str())?;
        gossip_topic = gossip
            .subscribe_and_join(topic_id, vec![endpoint_id])
            .await?;
    } else {
        topic_id = TopicId::from_bytes(rand::random());
        let endpoint_ids = vec![];
        gossip_topic = gossip.subscribe(topic_id, endpoint_ids).await?;
    }
    println!(
        "> endpoint id is: {}, topic: {} paste: {} {}",
        endpoint.id(),
        topic_id,
        endpoint.id(),
        topic_id
    );

    let (sender, reciever) = gossip_topic.split();

    let reciever_task = tokio::spawn(subscribe_loop(reciever));
    let sender_task = tokio::spawn(input_loop(sender));

    tokio::select! {
        result = reciever_task => result??,
        result = sender_task => result??,
        result = tokio::signal::ctrl_c() => result?,
    }

    router.shutdown().await?;

    Ok(())
}

async fn subscribe_loop(mut receiver: GossipReceiver) -> Result<()> {
    while let Some(event) = receiver.try_next().await? {
        if let Event::Received(msg) = event {
            println!("Received: {:?}", msg.content);
        }
    }

    Ok(())
}

async fn input_loop(sender: GossipSender) -> Result<()> {
    let mut cnt = rand::random_range(1..100);
    loop {
        if let Err(error) = sender
            .broadcast(("sup".to_string() + cnt.to_string().as_str()).into())
            .await
        {
            eprintln!("broadcast failed: {error}");
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(10)).await;
        cnt += 1;
    }
}
