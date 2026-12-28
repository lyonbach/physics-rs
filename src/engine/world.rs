use crate::body::Body;

use super::environment::Environment;
use super::particle::Particle;
use super::spring::Spring;
use super::slot::Slot;

pub struct World {
    pub particles: Slot<Particle>,
    pub springs: Slot<Spring>,
    pub objects: Slot<Body>,
    pub environment: Environment,
}

impl World {
    pub fn new() -> Self {
        World {
            particles: Slot::new(),
            springs: Slot::new(),
            objects: Slot::new(),
            environment: Environment::new(0.0, 0.0, 1.0, 0.5)
                .as_earth(),
        }
    }

    pub fn add_particle(&mut self, particle: Particle) -> usize {
        self.particles.insert(particle)
    }

    pub fn add_spring(&mut self, spring: Spring) -> usize {
        self.springs.insert(spring)
    }

    pub fn add_object(&mut self, object: Body) -> usize {
        self.objects.insert(object)
    }

    pub fn remove_particle(&mut self, particle_id: usize) {
        self.particles.remove(particle_id);
    }

    pub fn remove_spring(&mut self, spring_id: usize) {
        self.springs.remove(spring_id);
    }

    pub fn remove_object(&mut self, object_id: usize) {
        self.objects.remove(object_id);
    }
}
