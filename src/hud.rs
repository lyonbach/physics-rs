use macroquad::text::draw_multiline_text;
use crate::engine::solver::Solver;
use crate::engine::world::World;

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

    pub fn render(&mut self, world: &World, solver: &Solver, dt: f32) {
        let fps = 1.0 / dt;
        let color = macroquad::color::WHITE;
        let mut particles_text = "".to_string();
        for particle in world.particles.iter() {
            particles_text.push_str(&format!("{}, ", particle.id));
        }

        let mut springs_text = "".to_string();
        for spring in world.springs.iter() {
            springs_text.push_str(&format!("{}, ", spring.id));
        }

        let mut objects_text = "".to_string();
        for object in world.objects.iter() {
            objects_text.push_str(&format!("{}, ", object.id));
        }
        let text = format!(
            "FPS: {:.2}\nSimulation Time: {:.2}\nParticles: {}\nSprings: {}\nObjects: {}",
            fps,
            solver.simulation_time,
            particles_text,
            springs_text,
            objects_text,
        );
        let x = 10.0;
        let y = 10.0;
        let font_size = 20.0;
        draw_multiline_text(&text, x, y+self.offset_y, font_size, Some(1.5), color);

        // Draw simulation bounds
        let (min_x, min_y) = (solver.bounds.min.x, solver.bounds.min.y);
        let (max_x, max_y) = (solver.bounds.max.x, solver.bounds.max.y);
        macroquad::shapes::draw_rectangle_lines(min_x, min_y, max_x - min_x, max_y - min_y, 2.0, color);
    }
}