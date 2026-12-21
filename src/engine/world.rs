use crate::engine::particle;
use crate::triangle::Triangle;

use super::environment::Environment;
use super::particle::Particle;
use super::spring::Spring;

pub struct World {
    pub particles: Vec<Particle>,
    pub springs: Vec<Spring>,
    pub objects: Vec<Triangle>,
    pub environment: Environment,
}

impl World {
    pub fn new() -> Self {
        World {
            particles: Vec::new(),
            springs: Vec::new(),
            objects: Vec::new(),
            environment: Environment::new(0.0, 0.0, 1.0, 0.5)
                .as_earth(),
        }
    }

    pub fn add_particle(&mut self, particle: Particle) -> usize {
        self.particles.push(particle);
        self.particles.len() - 1
    }

    pub fn add_spring(&mut self, spring: Spring) -> usize {
        self.springs.push(spring);
        self.springs.len() - 1
    }

    pub fn add_object(&mut self, object: Triangle) -> usize {
        self.objects.push(object);
        self.objects.len() - 1
    }

    pub fn remove_particle(&mut self, particle_id: usize) {
        for particle in &self.particles {
            if particle.id == particle_id {
                self.particles.swap_remove(self.particles.iter().position(|p| p.id == particle_id).unwrap());
                break;
            }
        }
    }

    pub fn remove_spring(&mut self, spring_id: usize) {
        for spring in &self.springs {
            if spring.id == spring_id {
                self.springs.swap_remove(self.springs.iter().position(|s| s.id == spring_id).unwrap());
                break;
            }
        }
    }

    pub fn remove_object(&mut self, object_id: usize) {
        for object in &self.objects {
            if object.id == object_id {
                self.objects.swap_remove(self.objects.iter().position(|o| o.id == object_id).unwrap());
                break;
            }
        }
    }

}
