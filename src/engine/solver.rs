use super::constants::ABSOLUTE_EPSILON;
use super::math::Vec2f;
use super::world::World;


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

        let apply_spring_forces = |world: &mut World| {
            for s in world.springs.iter() {
                let (ia, ib) = (s.particle_a, s.particle_b);
                let (k, c, rest) = (s.stiffness, s.damping, s.rest_length);

                let pa = world.particles.get(ia).unwrap();
                let pb = world.particles.get(ib).unwrap();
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
                let pa = world.particles.get_mut(s.particle_a).unwrap();
                pa.apply(fa);
                let pb = world.particles.get_mut(s.particle_b).unwrap();
                pb.apply(fb);
            }
            };

        let apply_gravity = |world: &mut World| {
            let g = world.environment.gravity;
            for particle in world.particles.iter_mut() {
                particle.apply_acc(Vec2f { x: 0.0, y: g });
            }
        };

        let resolve_boundary_collisions = |world: &mut World| {
            let e = world.environment.restitution;
            let g = world.environment.gravity;
            let mu = world.environment.friction;
            for i in 0..world.particles.len() {
                let particle = world.particles.get_mut(i).unwrap();
                // particle.apply_acc(Vec2f::new(0.0, g));
                // particle.step(dt);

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
            }
        };

        let integrate_particles = |world: &mut World| {
            for particle in world.particles.iter_mut() {
                particle.step(dt);
            }
        };

        apply_spring_forces(world);
        apply_gravity(world);
        integrate_particles(world);
        resolve_boundary_collisions(world);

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
