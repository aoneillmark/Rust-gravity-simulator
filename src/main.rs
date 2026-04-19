mod vec2;
mod particle;
mod simulator;
mod protocol;

use axum::{Router, routing::get, extract::ws::{WebSocketUpgrade, WebSocket, Message}};

use std::time::Duration;

use crate::particle::Particle;
use crate::simulator::Simulator;
use crate::protocol::{ClientMessage, SimulationUpdate, ParticleState};

async fn ws_handler(ws: WebSocketUpgrade) -> impl axum::response::IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    // 1. wait for the client's config message
    let Some(Ok(msg)) = socket.recv().await else { return; };

    // 2. build a Simulator from it
    let Message::Text(text) = msg else { return; };
    let client_message: ClientMessage = serde_json::from_str(&text).unwrap();
    
    let mut particles_for_sim: Vec<Particle> = Vec::new();
    for i in 0..client_message.particles.len() {
        let p_i: Particle = Particle::new(
            client_message.particles[i].mass,
            client_message.particles[i].radius,
            client_message.particles[i].x,
            client_message.particles[i].y,
        );
        particles_for_sim.push(p_i);

    }

    let mut sim: Simulator = Simulator::new(
        particles_for_sim,
    );

    // 3. loop:
    let mut tick: u64 = 0;
    loop {
        sim.simulate_one_step(client_message.timestep);
        tick += 1;

        let update = SimulationUpdate {
            tick,
            particles: sim.get_particles().iter().map(|p| ParticleState {
                x: p.get_position().x,
                y: p.get_position().y,
                radius: p.get_radius(),
            }).collect(),
        };
        let json = serde_json::to_string(&update).unwrap();

        if socket.send(Message::Text(json.into())).await.is_err() {
            break; // client disconnected
        }

        tokio::time::sleep(Duration::from_millis(16)).await;
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/ws", get(ws_handler));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}