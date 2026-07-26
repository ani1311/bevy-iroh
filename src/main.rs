use anyhow::Result;
use bevy_iroh::{bevy::create_bevy_app, network_bridge::setup_network};

fn main() -> Result<()> {
    let network_bridge = setup_network()?;
    create_bevy_app(network_bridge);
    Ok(())
}
