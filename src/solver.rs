use macroquad::window::{screen_height, screen_width};

use crate::constants::ABSOLUTE_EPSILON;
use crate::math::Vec2;
use crate::world::World;


struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}


pub struct Solver {
    pub simulation_time: f32,
    pub simulation_step: f32,
    pub bounds: Bounds,
}

impl Solver {
    pub fn new() -> Self {
        Self {
            simulation_time: 0.0,
            simulation_step: 1.0 / 600.0,
            bounds: Bounds {
                min: Vec2::new(0.0, 0.0),
                max: Vec2::new(screen_width(), screen_height()),
            },
        }
    }

    pub fn with_step(mut self, step: f32) -> Solver {
        self.simulation_step = step;
        self
    }

    pub fn with_bounds(mut self, min: Vec2, max: Vec2) -> Solver {
        self.bounds = Bounds { min, max };
        self
    }

    pub fn step(&mut self, world: &mut World, dt: f32) {
        for i in 0..world.springs.len() {

            let s = &world.springs[i];
            let (ia, ib) = (s.particle_a, s.particle_b);
            let (k, c, rest) = (s.stiffness, s.damping, s.rest_length);

            let pa = &world.particles[ia];
            let pb = &world.particles[ib];
            let diff = pa.pos.sub(pb.pos);
            let length = diff.length();

            if length < ABSOLUTE_EPSILON {
                continue;
            }

            let mag = (rest - length) * k;
            let dir = diff.scale(1.0 / length);

            let rel_v = pa.vel.sub(pb.vel).dot(dir);
            let f = dir.scale(mag - c * rel_v);
            let fa = f;
            let fb = f.scale(-1.0);

            // Apply the forces to the particles
            let pa = &mut world.particles[s.particle_a];
            pa.apply(fa);
            let pb = &mut world.particles[s.particle_b];
            pb.apply(fb);


        }

        let e = world.environment.restitution;
        let g = world.environment.gravity;
        let mu = world.environment.friction;
        for i in 0..world.particles.len() {
            let particle = &mut world.particles[i];
            particle.apply_acc(Vec2::new(0.0, g));
            particle.step(dt);

            // First we check the collision.
            let mut vel_x: f32 = particle.vel.x;
            let mut vel_y: f32 = particle.vel.y;
            let (vx_in, vy_in) = (particle.vel.x, particle.vel.y);
            if particle.pos.y < self.bounds.min.y {
                particle.pos.y = self.bounds.min.y;
                let delta_vt = vy_in * mu * (1.0 + e);  // Find the shear velocity change due to friction
                vel_y = self.eliminate_jitter(vel_y * -1.0 * e, g, dt);
                vel_x = self.eliminate_jitter((vel_x.abs() - delta_vt.abs()).max(0.0) * vel_x.signum(), g, dt);
            }
            if particle.pos.y > self.bounds.max.y {
                particle.pos.y = self.bounds.max.y;
                let delta_vt = vy_in * mu * (1.0 + e);
                vel_y = self.eliminate_jitter(vel_y * -1.0 * e, g, dt);
                vel_x = self.eliminate_jitter((vel_x.abs() - delta_vt.abs()).max(0.0) * vel_x.signum(), g, dt);
            }
            if particle.pos.x < self.bounds.min.x {
                particle.pos.x = self.bounds.min.x;
                let delta_vt = vx_in * mu * (1.0 + e);
                vel_x = self.eliminate_jitter(vel_x * -1.0 * e, g, dt);
                vel_y = self.eliminate_jitter((vel_y.abs() - delta_vt.abs()).max(0.0) * vel_y.signum(), g, dt);
            }
            if particle.pos.x > self.bounds.max.x {
                particle.pos.x = self.bounds.max.x;
                let delta_vt = vx_in * mu * (1.0 + e);
                vel_x = self.eliminate_jitter(vel_x * -1.0 * e, g, dt);
                vel_y = self.eliminate_jitter((vel_y.abs() - delta_vt.abs()).max(0.0) * vel_y.signum(), g, dt);
            }
            particle.vel.x = vel_x;
            particle.vel.y = vel_y;
        }

        self.simulation_time += dt;
    }

    fn eliminate_jitter(&self, velocity: f32, gravity: f32, dt: f32) -> f32 {
        if velocity.abs() < 2.0 * gravity * dt {
            0.0
        } else {
            velocity
        }
    }

}