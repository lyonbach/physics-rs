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
            match particle.fixed {
                true => draw_circle(particle.pos.x, particle.pos.y, 5.0, RED),
                false => draw_circle(particle.pos.x, particle.pos.y, 5.0, YELLOW),
            }
        }
        for spring in &world.springs {
            let a = &world.particles[spring.particle_a];
            let b = &world.particles[spring.particle_b];
            let current_length = ((b.pos.x - a.pos.x).powi(2) + (b.pos.y - a.pos.y).powi(2)).sqrt();
            let diff = current_length - spring.rest_length;
            let magnitude = (diff.abs() / spring.rest_length).min(1.0);

            draw_line(a.pos.x, a.pos.y, b.pos.x, b.pos.y, 2.0, GRAY);
            let color = if diff > 0.0 {
                Color::new(1.0, 0.0, 0.0, magnitude*1000.0)
            } else {
                Color::new(0.0, 0.0, 1.0, magnitude*1000.0)
            };
            draw_line(a.pos.x, a.pos.y, b.pos.x, b.pos.y, 2.0, color);
        }
    }
}
