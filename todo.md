# Minimal Bevy + Iroh P2P Movement TODO

## Goal

Build the smallest useful multiplayer prototype:

- Run two copies of the game.
- Main menu contains Create, ticket input, and Join controls.
- One player creates a session and gets a ticket.
- The other player joins from the same main menu with that ticket.
- Each player controls one circle with the arrow keys.
- Each peer sends its own circle position to the other peer.
- Each game shows both circles moving.

This is intentionally a simple peer-authoritative demo, not production netcode.

## How Codex should help

- Teach me how to implement each task; do not implement it for me.
- Give small, relevant code examples in responses.
- Do not edit source files unless I explicitly ask for a specific edit.
- Editing `todo.md` is allowed only when I explicitly request it.
- Keep responses super small and focused on the immediate next step.

## Explicit non-goals

Do not add these until the basic two-circle demo works:

- Lobby, ready state, or Start Game flow
- Host-authoritative simulation
- Input prediction or reconciliation
- Snapshot interpolation
- Physics synchronization
- More than two players
- Player names, chat, accounts, or matchmaking
- Reconnection, migration, or late-join state recovery
- Anti-cheat or validation beyond decoding messages safely
- Separate high-frequency gameplay protocols

## 1. Finish the minimal main menu

- [x] Register a Bevy application state.
- [x] Spawn a 2D camera once at startup.
- [x] Spawn and clean up the main-menu UI.
- [x] Detect presses on Create and Join.
- [ ] Keep only `MainMenu` and `InGame` states.
- [ ] Add an editable ticket field directly below the Join button.
- [ ] Keep Create and Join controls on the same main-menu screen.
- [ ] Add status/error text to the main menu.
- [ ] Define a small connection-status resource with values such as Idle,
      Creating, Joining, and Failed.
- [ ] Disable repeated Create/Join actions while one request is running.

**Checkpoint:** one menu shows Create, ticket input, Join, and status text. No
networking yet.

## 2. Make the one-player game work

- [ ] Move the old player spawning logic into an `OnEnter(GameState::InGame)`
      system.
- [ ] Mark the player and other game entities with
      `DespawnOnExit(GameState::InGame)`.
- [ ] Run movement only while `GameState::InGame` is active.
- [ ] Use delta time so movement speed does not depend on frame rate.
- [ ] Give the local circle a component that identifies it as the local player.
- [ ] Add a second circle placeholder for the remote player.
- [ ] Use clearly different colors for the local and remote circles.

**Checkpoint:** in a temporary local-only test, one circle moves and the other
stays still. Neither circle exists in menu states.

## 3. Define the tiny wire format

- [ ] Define one serializable gameplay message containing:
  - [ ] Protocol version
  - [ ] Sender endpoint/player ID
  - [ ] Position `x`
  - [ ] Position `y`
- [ ] Keep message encoding and decoding independent from Bevy systems.
- [ ] Ignore malformed messages instead of crashing.
- [ ] Ignore messages with an unsupported protocol version.
- [ ] Unit-test a message encode/decode round trip.

For the MVP, every peer is authoritative over its own position. Receiving a
position simply replaces the remote circle's position.

## 4. Define the Bevy/network boundary

- [ ] Replace the empty functions in `network.rs` with a Bevy `NetworkPlugin`.
- [ ] Define the only commands Bevy needs initially:
  - [ ] Create session
  - [ ] Join session with a ticket string
  - [ ] Send local position
  - [ ] Leave session
- [ ] Define the only events networking needs to return:
  - [ ] Session created with ticket
  - [ ] Connected
  - [ ] Remote position received
  - [ ] Disconnected
  - [ ] Operation failed with readable text
- [ ] Connect Bevy and networking with command/event channels.
- [ ] Store the Bevy ends of the channels in a resource.
- [ ] Start one long-lived asynchronous networking task.
- [ ] Drain incoming events without blocking a Bevy frame.
- [ ] Make the networking task own the Iroh endpoint, router, gossip sender,
      and gossip receiver for their full lifetime.

**Rule:** never put an Iroh `.await`, terminal input loop, or infinite receive
loop directly inside a normal Bevy system.

## 5. Reduce the current Iroh example

- [ ] Remove `clap` parsing from the game path.
- [ ] Remove standard-input reading and the input thread.
- [ ] Remove chat names and arbitrary text messages.
- [ ] Keep only the code needed to:
  - [ ] Start an endpoint, router, and gossip instance
  - [ ] Create a random topic
  - [ ] Encode a ticket containing the topic and host endpoint address
  - [ ] Decode a ticket
  - [ ] Subscribe or join the topic
  - [ ] Send a position message
  - [ ] Receive a position message
  - [ ] Shut down
- [ ] Keep `Ticket` text serialization independent and testable.
- [ ] Unit-test ticket text round trips and invalid ticket text.

## 6. Create a session from the main menu

- [ ] When Create is pressed, send Create session exactly once.
- [ ] Set the menu status to `Creating session...` without blocking the UI.
- [ ] Do not call or await Iroh directly from the button system.
- [ ] Create the endpoint, gossip topic, subscription, and ticket in the
      networking task.
- [ ] Return the ticket to Bevy.
- [ ] Store the ticket in a small session resource.
- [ ] Enter `InGame` when the Session created event arrives.
- [ ] Show the ticket on screen so it can be transferred to the second game.
- [ ] Print the ticket to the terminal as a simple MVP fallback for copying.
- [ ] Show `Waiting for peer` until a remote message arrives.
- [ ] Show creation errors in the main-menu status text and re-enable controls.

**Checkpoint:** Create enters the game and produces a real join ticket.

## 7. Join a session from the main menu

- [ ] Use the main menu's editable ticket field, Join button, and status text.
- [ ] Trim whitespace and reject an empty ticket before connecting.
- [ ] When Join is pressed, send Join session exactly once.
- [ ] Set the menu status to `Joining...` without blocking the UI.
- [ ] Do not call or await Iroh directly from the button system.
- [ ] Decode the ticket and join its topic in the networking task.
- [ ] Enter `InGame` after the networking task reports Connected.
- [ ] Show join errors in the main-menu status text and re-enable controls.

**Checkpoint:** a second process can join the creator using its ticket.

## 8. Synchronize the two circles

- [ ] Give each process a stable ID using its Iroh endpoint ID.
- [ ] Move only the local circle from local keyboard input.
- [ ] Send the local position at a small fixed network rate, such as 15 times
      per second, rather than every render frame.
- [ ] Do not send when there is no active session.
- [ ] Convert received position events into updates of the remote circle.
- [ ] Never apply a received position to the local circle.
- [ ] Send one position immediately after connecting so both peers appear.
- [ ] Clamp positions to the visible game area on both peers.

For now, directly assign the received position. Visible jitter is acceptable.

**MVP checkpoint:** two processes show two circles, and moving either local
circle updates the corresponding remote circle in the other process.

## 9. Minimal leave and shutdown

- [ ] Add an Escape or Leave action that returns to `MainMenu`.
- [ ] Send Leave session before clearing local session state.
- [ ] Drop gossip sender/receiver state.
- [ ] Shut down the router and endpoint cleanly.
- [ ] Clear the stored ticket and remote-player state.
- [ ] Ignore late events from a session that has already ended.
- [ ] Shut down networking when the application exits.

## 10. Verification

- [ ] Run `cargo fmt`.
- [ ] Run `cargo clippy --all-targets` and resolve relevant warnings.
- [ ] Run `cargo test`.
- [ ] Start a host and confirm a ticket is produced.
- [ ] Start a guest and join with that ticket.
- [ ] Move the host circle and observe it in the guest window.
- [ ] Move the guest circle and observe it in the host window.
- [ ] Confirm each peer cannot control the other peer's circle.
- [ ] Leave and return to the menu without circles or UI being left behind.
- [ ] Test one malformed ticket without crashing.

## Immediate next task

- [ ] Keep `GameState` unchanged: only `MainMenu` and `InGame`.
- [ ] Add ticket input, Join, and status text to the existing main menu.
- [ ] Add an Idle/Creating/Joining/Failed status resource.
- [ ] For now, make button presses update status text only.
- [ ] Do not touch Iroh until both buttons and ticket validation work locally.
