---
title: "Building a simple P2P Game"
sub_title: Using Bevy and Iroh
author: PixelatedPlazma
---



What is the game?
===
<!-- font_size: 4 -->

- Player is a dot, can move around.
- Player can see other players.
- No server.



<!-- end_slide -->

<!-- font_size: 2 -->

Basic Bevy setup
===

Create simple app:
```rust
fn main() {
    bevy::app::App::new().add_plugins(DefaultPlugins)
    .add_systems(Startup, startup)
    .add_systems(Update, update)
    .run();
}
```
<!-- end_slide -->


<!-- font_size: 2 -->
Create a player (a circle)
===


```rust
#[derive(Component)]
struct User;
Create simple app:

// in setup
commands.spawn((
    User,
    Mesh2d(circle),
    MeshMaterial2d(materials.add(Color::from(BLUE))),
    Transform::default(),
));

```

<!-- end_slide -->

<!-- font_size: 2 -->
Move the player on keys 
===

```rust
fn update(mut query: Query<&mut Transform, With<User>>, keys: Res<ButtonInput<KeyCode>>) {
    let vel = 4.0;
    let Ok(mut transform) = query.single_mut() else {
        println!("Value not found");
        return;
    };

    for key in keys.get_pressed() {
        match key {
            KeyCode::ArrowLeft => {
                (*transform).translation.x -= vel;
            }
            KeyCode::ArrowRight => {
                (*transform).translation.x += vel;
            }
            KeyCode::ArrowUp => {
                (*transform).translation.y += vel;
            }
            KeyCode::ArrowDown => {
                (*transform).translation.y -= vel;
            }
            _ => {}
        }
    }
}
```
<!-- end_slide -->

<!-- font_size: 2 -->
Now to create the p2p connection, we do some iroh stuff:
```
let topic = TopicId::from_bytes(rand::random());
let endpoint = Endpoint::bind(presets::N0).await?;
```
Create and join gossip, which gives us a sender and receier
```
let gossip = Gossip::builder().spawn(endpoint.clone());
let (sender, receiver) = gossip
  .subscribe_and_join(topic, endpoint_ids)
  .await?
  .split();
```
