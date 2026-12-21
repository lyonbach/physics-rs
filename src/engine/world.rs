use super::environment::Environment;
use super::particle::Particle;
use super::spring::Spring;

pub struct World {
    pub particles: Vec<Particle>,
    pub springs: Vec<Spring>,
    pub objects: Vec<usize>,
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

    pub fn add_object(&mut self, object_id: usize) -> usize {
        self.objects.push(object_id);
        self.objects.len() - 1
    }

}
