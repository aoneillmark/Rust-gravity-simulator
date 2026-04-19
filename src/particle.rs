use crate::vec2::Vec2;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Particle {
    mass: f64,
    radius: f64,
    position: Vec2,
    velocity: Vec2,
    force: Vec2,
}

impl Particle {
    pub fn new(mass: f64, radius: f64, x_pos: f64, y_pos: f64) -> Self {
        Self {mass: mass, 
            radius: radius, 
            position: Vec2::new(x_pos,y_pos), 
            velocity: Vec2::zero(),
            force: Vec2::zero(),
        }
    }

    // getters and setters 
    // (possibly a bit redundant in rust 
    // but just for simplicity as I reimplement C++)

    pub fn get_mass(&self) -> f64 {
        self.mass
    }

    pub fn get_force(&self) -> Vec2 {
        self.force
    }

    pub fn set_force(&mut self, f: Vec2) {
        self.force = f;
    }

    pub fn get_radius(&self) -> f64 {
        self.radius
    }

    pub fn get_position(&self) -> Vec2 {
        self.position
    }

    pub fn set_position(&mut self, p: Vec2) {
        self.position = p;
    }

    pub fn get_velocity(&self) -> Vec2 {
        self.velocity
    }

    pub fn set_velocity(&mut self, v: Vec2) {
        self.velocity = v;
    }

    // Meaty functions

    pub fn calculate_acceleration(&self, force: Vec2) -> Vec2 {
        // f = ma
        // a = f/m
        force * (1.0/(self.mass))
    }

    pub fn apply_acceleration(&mut self, a: Vec2, t: f64) {
        // v = u + at
        self.velocity = self.velocity + (a * t);
    }

    pub fn schmove(&mut self, t: f64) {
        // s_f = s_i + vt
        self.position = self.position + (self.velocity * t);
    }

    pub fn move_with_force(&mut self, t: f64) {
        let a: Vec2 = self.calculate_acceleration(self.force);
        self.apply_acceleration(a, t);
        self.schmove(t);
    }
}