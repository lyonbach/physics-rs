//! Defines a Particle struct representing a point mass in 2D space with position, velocity, acceleration, and force.
use super::math::Vec2f;


#[derive(Debug, Clone)]
pub struct Particle {
    pub id   : usize,  // Names will be stored as a mapping somewhere else.
    pub force: Vec2f,
    pub acc  : Vec2f,
    pub vel  : Vec2f,
    pub pos  : Vec2f,
    pub mass : f32,
    pub fixed: bool,
    external_acc: Vec2f,
}

impl Particle {
    pub fn new(id: usize) -> Particle {
        Particle {
            id,
            force: Vec2f::zero(),
            acc  : Vec2f::zero(),
            vel  : Vec2f::zero(),
            pos  : Vec2f::zero(),
            mass : 1.0,
            fixed: false,
            external_acc: Vec2f::zero(),
        }
    }

    pub fn with_pos(mut self, pos: Vec2f) -> Particle {
        self.pos = pos;
        self
    }
    
    pub fn with_vel(mut self, vel: Vec2f) -> Particle {
        self.vel = vel;
        self
    }

    pub fn with_acc(mut self, acc: Vec2f) -> Particle {
        self.acc = acc;
        self
    }

    pub fn with_mass(mut self, mass: f32) -> Particle {
        assert!(mass > 0.0);
        self.mass = mass;
        self
    }

    pub fn as_fixed(mut self) -> Particle {
        self.fixed = true;
        self
    }

    pub fn step(&mut self, dt: f32) {
        if self.fixed {
            return;
        }
        self.acc = self.force.scale(1.0 / self.mass);
        self.acc.add_to(self.external_acc);
        self.vel.add_to(self.acc.scale(dt));
        self.pos.add_to(self.vel.scale(dt));
        self.force = Vec2f::zero();
        self.external_acc = Vec2f::zero();
    }

    pub fn apply(&mut self, force: Vec2f) {
        if self.fixed {
            return;
        }
        self.force.add_to(force);
    }

    pub fn apply_acc(&mut self, acc: Vec2f) {
        if self.fixed {
            return;
        }
        self.external_acc.add_to(acc);
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_mass_should_panic() {
        let result = std::panic::catch_unwind(|| {
            Particle::new(1).with_mass(0.0);
        });
        assert!(result.is_err());
    }

    #[test]
    fn no_force_should_not_move() {
        let initial_pos = Vec2f::zero();
        let mut p1 = Particle::new(1)
            .with_mass(1.0)
            .with_pos(initial_pos);

        let dt = 1.0; // 1 second
        p1.step(dt);
       
        assert_eq!(p1.pos, initial_pos);
    }

    #[test]
    fn unit_force_should_move() {
        let initial_pos = Vec2f::zero();
        let mut p1 = Particle::new(1)
            .with_mass(1.0)
            .with_pos(initial_pos);

        let force = Vec2f::new(1.0, 0.0);
        p1.apply(force);

        let dt = 1.0; // 1 second
        p1.step(dt);

        assert_ne!(p1.pos, initial_pos);
        assert_eq!(p1.pos, Vec2f::new(1.0, 0.0));
    }

    #[test]
    fn force_is_cleared_after_step() {
        let mut p = Particle::new(1);
        p.apply(Vec2f::new(1.0, 0.0));
        p.step(1.0);
        p.step(1.0);   // no force this time
        assert_eq!(p.vel, Vec2f::new(1.0, 0.0));   // velocity stays the same
        assert_eq!(p.pos, Vec2f::new(2.0, 0.0));
    }

    #[test]
    fn heavier_moves_less() {
        let mut p = Particle::new(1).with_mass(2.0);
        p.apply(Vec2f::new(1.0, 0.0));
        p.step(1.0);
        assert_eq!(p.pos, Vec2f::new(0.5, 0.0));
    }

    #[test]
    fn small_step_should_move_correctly() {
        let mut p = Particle::new(1).with_mass(1.0);
        let dt = 0.001; // small time step
        for _ in 0..1000 {
            p.apply(Vec2f::new(1.0, 0.0));
            p.step(dt);
        }
        // analytic: x = ½·a·t² = 0.5
        assert!((p.pos.x - 0.5).abs() < 1e-3, "x was {}", p.pos.x);
        assert_eq!(p.pos.y, 0.0);
    }

    #[test]
    fn fixed_particle_should_not_move() {
        let initial_pos = Vec2f::zero();
        let mut p = Particle::new(1)
            .with_mass(1.0)
            .with_pos(initial_pos)
            .with_vel(Vec2f::new(10.0, 0.0))
            .as_fixed();

        for _ in 0..1000 {
            p.apply(Vec2f::new(1.0, 0.0));
            p.step(1.0);
        }

        assert_eq!(p.pos, initial_pos);
    }

}