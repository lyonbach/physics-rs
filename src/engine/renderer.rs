use super::world::World;

pub struct Renderer {}

use macroquad::prelude::*;

impl Renderer {
    pub fn new() -> Self {
        Renderer {}
    }

    pub fn clear(&self) {
        clear_background(BLACK);
    }

    pub fn render(&self, world: &World, step: f32) {
        for particle in world.particles.iter() {
            match particle.fixed {
                true => draw_circle(particle.pos.x, particle.pos.y, 5.0, RED),
                false => draw_circle(particle.pos.x, particle.pos.y, 5.0, YELLOW),
            }

            // Temporary
            for particle in world.particles.iter() {
                let next_pos = particle.pos.add(particle.vel.scale(step)); // Assuming dt = 1.0 for rendering purposes
                draw_line(particle.pos.x, particle.pos.y, next_pos.x, next_pos.y, 1.0, GREEN);
            }
        }
        for spring in world.springs.iter() {
            let a = world.particles.get(spring.particle_a).unwrap();
            let b = world.particles.get(spring.particle_b).unwrap();
            
            let current_length = ((b.pos.x - a.pos.x).powi(2) + (b.pos.y - a.pos.y).powi(2)).sqrt();
            let diff = current_length - spring.rest_length;
            let tension = spring.stiffness * diff.abs();
            
            let f_ref = 5000.0 * world.environment.gravity;   // mass 5000 × g
            let magnitude = (tension / f_ref).min(1.0);

            draw_line(a.pos.x, a.pos.y, b.pos.x, b.pos.y, 2.0, GRAY);
            let color = if diff > 0.0 {
                Color::new(1.0, 0.0, 0.0, magnitude)
            } else {
                Color::new(0.0, 0.0, 1.0, magnitude)
            };
            draw_line(a.pos.x, a.pos.y, b.pos.x, b.pos.y, 2.0, color);
        }
    }

}
