use crate::constants::ABSOLUTE_EPSILON;
use crate::math::Vec2;
use crate::world::World;


pub struct Solver {
    pub simulation_time: f32,
    pub simulation_step: f32,
}

impl Solver {
    pub fn new() -> Self {
        Self {
            simulation_time: 0.0,
            simulation_step: 1.0 / 600.0,
        }
    }

    pub fn with_step(mut self, step: f32) -> Solver {
        self.simulation_step = step;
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
            let dir = diff.normalize();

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

        for i in 0..world.particles.len() {
            // We apply what is to be applied here now.
            let particle = &mut world.particles[i];
            particle.apply_acc(Vec2::new(0.0, world.environment.gravity));
            particle.step(dt);
        }

        self.simulation_time += dt;
    }

}