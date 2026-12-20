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

    fn get_average_pos(&self, world: &World) -> (i32, i32) {
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let count = world.particles.len() as f32;
        if count == 0.0 {
            return (0, 0);
        }
        for particle in &world.particles {
            sum_x += particle.pos.x;
            sum_y += particle.pos.y;
        }
        ((sum_x / count) as i32, (sum_y / count) as i32)
    }

    fn get_average_vel(&self, world: &World) -> (i32, i32) {
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let count = world.particles.len() as f32;
        if count == 0.0 {
            return (0, 0);
        }
        for particle in &world.particles {
            sum_x += particle.vel.x;
            sum_y += particle.vel.y;
        }
        ((sum_x / count) as i32, (sum_y / count) as i32)
    }

    pub fn render(&mut self, world: &World, solver: &Solver, dt: f32) {
        let fps = 1.0 / dt;
        let (avg_px, avg_py) = self.get_average_pos(world);
        let (avg_vx, avg_vy) = self.get_average_vel(world);
        let text = format!(
            "FPS: {:.2}\nSimulation Time: {:.2}\nParticles: {}\nSprings: {}\nAverage Pos: ({:.2}, {:.2})\nAverage Vel: ({:.2}, {:.2})",
            fps,
            solver.simulation_time,
            world.particles.len(),
            world.springs.len(),
            avg_px,
            avg_py,
            avg_vx,
            avg_vy,
        );
        let x = 10.0;
        let y = 10.0;
        let font_size = 20.0;
        let color = macroquad::color::WHITE;
        draw_multiline_text(&text, x, y+self.offset_y, font_size, Some(1.5), color);

        // Draw simulation bounds
        let (min_x, min_y) = (solver.bounds.min.x, solver.bounds.min.y);
        let (max_x, max_y) = (solver.bounds.max.x, solver.bounds.max.y);
        macroquad::shapes::draw_rectangle_lines(min_x, min_y, max_x - min_x, max_y - min_y, 2.0, color);
    }
}