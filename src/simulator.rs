use crate::particle::Particle;
use crate::vec2::Vec2;

const GRAVITATIONAL_CONSTANT: f64 = 6.67e-11;
const RESTITUTION: f64 = 0.9;

pub struct Simulator {
    particles: Vec<Particle>
}

impl Simulator {
    // private

    fn grav_force_between_two_particles(a: &Particle, b: &Particle) -> Vec2 {
        // F = GMm / R^2
        let r = a.get_position().distance_to(b.get_position());
        let m_a: f64 = a.get_mass();
        let m_b: f64 = b.get_mass();
        let magnitude: f64 = (GRAVITATIONAL_CONSTANT * m_a * m_b) / (r.powi(2));

        let dir: Vec2 = b.get_position() - a.get_position();

        dir.normalised() * magnitude
    }

    fn calculate_and_assign_forces_for_each_particle(&mut self) {
        for i in 0..self.particles.len() {
            self.particles[i].set_force(Vec2::zero());
        }

        for i in 0..self.particles.len() {
            for j in (i+1)..self.particles.len() {
                let f: Vec2 = Self::grav_force_between_two_particles(&self.particles[i], &self.particles[j]);
                // borrow checker moment - mut and immut separated
                let force_i: Vec2 = self.particles[i].get_force() + f;
                self.particles[i].set_force(force_i);
                let force_j: Vec2 = self.particles[j].get_force() - f;
                self.particles[j].set_force(force_j);
            }
        }
    }

    fn calc_forces_and_move_all_particles(&mut self, t: f64) {
        self.calculate_and_assign_forces_for_each_particle();
        for p in self.particles.iter_mut() {
            p.move_with_force(t);
        }

        for i in 0..self.particles.len() {
            for j in (i+1)..self.particles.len() {
                let (left, right) = self.particles.split_at_mut(j);
                Self::resolve_collisions(&mut left[i], &mut right[0]);
            }
        }
    }

    fn resolve_collisions(a: &mut Particle, b: &mut Particle) {
        // check if they're colliding
        let R: f64 = a.get_radius() + b.get_radius();
        let e_dist: f64 = a.get_position().distance_to(b.get_position());

        if (e_dist < R) {
            // yep we're colliding

            // gonna do some elastic collision here
            // calculate normals
            let normal: Vec2 = ((b.get_position() - a.get_position()).normalised());
        
            // push them away from each other so they're not stuck
            // (with high velocities they can clip into each other, 
            // we're rectifying that here)
            let overlap: f64 = R - e_dist;
            // new post = old pos +/- (normal * overlap / 2)
            // borrow checker moment
            let new_pos_a = a.get_position() - (normal * overlap / 2.0);
            let new_pot_b = b.get_position() + (normal * overlap / 2.0);
            a.set_position(new_pos_a);
            b.set_position(new_pot_b);

            // velocity reflection (elastic)
            let v_a: Vec2 = a.get_velocity();
            let v_b: Vec2 = b.get_velocity();
            let m_a: f64 = a.get_mass();
            let m_b: f64 = b.get_mass();

            // relative velocity along normal
            let v_rel: f64 = (v_a - v_b).dot(normal);

            // resolve if they're approaching
            if (v_rel <= 0.0) {return};

            let impulse: f64 = (2.0 * v_rel) / (m_a + m_b);

            a.set_velocity((v_a - normal * (impulse * m_b)) * RESTITUTION);
            b.set_velocity((v_b + normal * (impulse * m_a)) * RESTITUTION);
        }
    }


    // public 

    pub fn new(initial_particles: Vec<Particle>) -> Self {
        Simulator {particles: initial_particles}
    }

    pub fn add_particle(&mut self, p: Particle) {
        self.particles.push(p);
    }

    pub fn get_particles(&self) -> &Vec<Particle> {
        &self.particles
    }

    pub fn simulate(&mut self, timestep: f64) {
        while 1 > 0 {
            self.calc_forces_and_move_all_particles(timestep);
        }
    }

    pub fn simulate_one_step(&mut self, timestep: f64) {
        self.calc_forces_and_move_all_particles(timestep);
    }

    pub fn simulate_capped(&mut self, timestep: f64, mut number_of_timesteps: i16) {
        while number_of_timesteps > 0 {
            self.calc_forces_and_move_all_particles(timestep);
            number_of_timesteps -= 1;
        }
    }
}