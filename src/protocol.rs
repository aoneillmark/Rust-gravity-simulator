use serde::{Serialize, Deserialize};

#[derive(Deserialize)]
pub struct ClientMessage {
    pub particles: Vec<ParticleConfig>,
    pub timestep: f64,
}

#[derive(Deserialize)]
pub struct ParticleConfig {
    pub mass: f64,
    pub radius: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
pub struct SimulationUpdate {
    pub tick: u64,
    pub particles: Vec<ParticleState>,
}

#[derive(Serialize)]
pub struct ParticleState {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}
