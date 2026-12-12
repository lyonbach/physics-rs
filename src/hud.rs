use macroquad::text::draw_multiline_text;
use crate::solver::Solver;
use crate::world::World;

pub struct Hud {
    pub offset_y: f32,
    // Extend with more HUD elements as needed, e.g., selected particle info, etc.
}

impl Hud {
    pub fn new() -> Hud {
        Hud {
            offset_y: 10.0,
        }
    }

    pub fn render(&mut self, world: &crate::world::World, solver: &Solver, dt: f32) {
        let fps = 1.0 / dt;
        let text = format!(
            "FPS: {:.2}\nSimulation Time: {:.2}\nParticles: {}\nSprings: {}",
            fps,
            solver.simulation_time,
            world.particles.len(),
            world.springs.len()
        );
        let x = 10.0;
        let y = 10.0;
        let font_size = 20.0;
        // let line_distance_factor = 1.5;
        let color = macroquad::color::WHITE;
        draw_multiline_text(&text, x, y+self.offset_y, font_size, Some(1.5), color);
    }
}