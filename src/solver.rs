use crate::constants::ABSOLUTE_EPSILON;
use crate::math::Vec2f;
use crate::world::World;


pub struct Bounds {
    pub min: Vec2f,
    pub max: Vec2f,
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
                min: Vec2f::new(0.0, 0.0),
                max: Vec2f::new(1024.0, 1024.0),
            },
        }
    }

    pub fn with_step(mut self, step: f32) -> Solver {
        self.simulation_step = step;
        self
    }

    pub fn with_bounds(mut self, min: Vec2f, max: Vec2f) -> Solver {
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
            particle.apply_acc(Vec2f::new(0.0, g));
            particle.step(dt);

            let (vx_in, vy_in) = (particle.vel.x, particle.vel.y);
            let (mut vel_x, mut vel_y) = (vx_in, vy_in);
            
            // Detect if the particle has hit the bounds
            let hit_x = particle.pos.x < self.bounds.min.x || particle.pos.x > self.bounds.max.x;
            let hit_y = particle.pos.y < self.bounds.min.y || particle.pos.y > self.bounds.max.y;

            // Clamp the particle position to the bounds to prevent it from going out of bounds
            particle.pos.x = particle.pos.x.clamp(self.bounds.min.x, self.bounds.max.x);
            particle.pos.y = particle.pos.y.clamp(self.bounds.min.y, self.bounds.max.y);

            // Handle collision response based on which bounds were hit
            if hit_x && hit_y {
                vel_x = self.eliminate_jitter(-e * vx_in, g, dt);
                vel_y = self.eliminate_jitter(-e * vy_in, g, dt);
            } else if hit_y {
                vel_y = self.eliminate_jitter(-e * vy_in, g, dt);
                vel_x = self.eliminate_jitter((vx_in.abs() - (vy_in * mu * (1.0 + e)).abs()).max(0.0) * vx_in.signum(), g, dt);
            } else if hit_x {
                vel_x = self.eliminate_jitter(-e * vx_in, g, dt);
                vel_y = self.eliminate_jitter((vy_in.abs() - (vx_in * mu * (1.0 + e)).abs()).max(0.0) * vy_in.signum(), g, dt);
            }

            particle.vel.x = vel_x;
            particle.vel.y = vel_y;

            // if particle.pos.y < self.bounds.min.y {
            //     particle.pos.y = self.bounds.min.y;
            //     let delta_vt = vy_in * mu * (1.0 + e);  // Find the shear velocity change due to friction
            //     vel_y = self.eliminate_jitter(vel_y * -1.0 * e, g, dt);
            //     vel_x = self.eliminate_jitter((vel_x.abs() - delta_vt.abs()).max(0.0) * vel_x.signum(), g, dt);
            // }
            // if particle.pos.y > self.bounds.max.y {
            //     particle.pos.y = self.bounds.max.y;
            //     let delta_vt = vy_in * mu * (1.0 + e);
            //     vel_y = self.eliminate_jitter(vel_y * -1.0 * e, g, dt);
            //     vel_x = self.eliminate_jitter((vel_x.abs() - delta_vt.abs()).max(0.0) * vel_x.signum(), g, dt);
            // }
            // if particle.pos.x < self.bounds.min.x {
            //     particle.pos.x = self.bounds.min.x;
            //     let delta_vt = vx_in * mu * (1.0 + e);
            //     vel_x = self.eliminate_jitter(vel_x * -1.0 * e, g, dt);
            //     vel_y = self.eliminate_jitter((vel_y.abs() - delta_vt.abs()).max(0.0) * vel_y.signum(), g, dt);
            // }
            // if particle.pos.x > self.bounds.max.x {
            //     particle.pos.x = self.bounds.max.x;
            //     let delta_vt = vx_in * mu * (1.0 + e);
            //     vel_x = self.eliminate_jitter(vel_x * -1.0 * e, g, dt);
            //     vel_y = self.eliminate_jitter((vel_y.abs() - delta_vt.abs()).max(0.0) * vel_y.signum(), g, dt);
            // }
            // particle.vel.x = vel_x;
            // particle.vel.y = vel_y;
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