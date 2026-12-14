use crate::world::World;

pub struct Renderer {}

use macroquad::prelude::*;

impl Renderer {
    pub fn new() -> Self {
        Renderer {}
    }
    pub fn clear(&self) {
        clear_background(BLACK);
    }

    pub fn render(&self, world: &World) {
        for particle in &world.particles {
            draw_circle(particle.pos.x, particle.pos.y, 5.0, YELLOW);
        }
        for spring in &world.springs {
            let a = &world.particles[spring.particle_a];
            let b = &world.particles[spring.particle_b];
            draw_line(a.pos.x, a.pos.y, b.pos.x, b.pos.y, 2.0, WHITE);
        }
    }
}
