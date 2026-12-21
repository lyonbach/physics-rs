mod engine;
mod hud;
mod triangle;

use macroquad::prelude::*;

use crate::triangle::{Triangle, TriangleDesc};
use crate::{
    hud::Hud,
    engine::particle::Particle,
    engine::renderer::Renderer,
    engine::solver::Solver,
    engine::spring::Spring,
    engine::world::World,
    engine::math::{self, Vec2f}
};

#[cfg(test)]
mod test_utilities;

fn window_conf() -> Conf {
    Conf {
        window_title: "Physics Sandbox".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world: World = World::new();
    let stiffness = 100000.0; // mass/s^2
    let damping = 1000.0;    // mass/s
    let mass = 100.0;

    let renderer = Renderer::new();
    let mut solver = Solver::new()
        .with_step(1.0/600.0)
        .with_bounds(Vec2f::new(300.0, 50.0), Vec2f::new(1080.0, 600.0));

    let mut hud = Hud::new();
    let mut triangle_desc = TriangleDesc { center: Vec2f::new(640.0, 360.0), size: 200.0, mass, stiffness, damping };

    let test_force_coeff = 1500.0;  // FIXME
    let mut accumulator = 0.0;
    loop {

        let keys_down = get_keys_down();
        for key in keys_down {
            if key == KeyCode::Escape {
                println!("Escape pressed, exiting...");
                return;
            }

            if key == KeyCode::W {
                for particle in &mut world.particles {
                    particle.apply_acc(math::Vec2f::new(0.0, -test_force_coeff));
                }
            }
            if key == KeyCode::S {
                for particle in &mut world.particles {
                    particle.apply_acc(math::Vec2f::new(0.0, test_force_coeff));
                }
            }
            if key == KeyCode::A {
                for particle in &mut world.particles {
                    particle.apply_acc(math::Vec2f::new(-test_force_coeff, 0.0));
                }
            }
            if key == KeyCode::D {
                for particle in &mut world.particles {
                    particle.apply_acc(math::Vec2f::new(test_force_coeff, 0.0));
                }
            }
        }
        for key in get_keys_released() {
            if key == KeyCode::R {
                if let Some(last) = world.objects.pop() {
                    println!("{}", world.objects.len());
                    for spring_id in last.springs {
                        world.remove_spring(spring_id);
                    }
                    for particle_id in last.particles {
                        world.remove_particle(particle_id);
                    }
                    world.remove_object(last.id);
                }
            }

        }

        if is_mouse_button_released(MouseButton::Left) {
            let mouse_pos = mouse_position();
            triangle_desc.center.x = mouse_pos.0;
            triangle_desc.center.y = mouse_pos.1;
            let obj = Triangle::new(&mut world, triangle_desc);
            println!("Created triangle with id: {}", obj.id);
            world.add_object(obj);
        }

        let dt = get_frame_time().min(0.05);
        accumulator += dt;
        while accumulator >= solver.simulation_step {
            solver.step(&mut world, solver.simulation_step);
            accumulator -= solver.simulation_step;
        }
        renderer.clear();
        renderer.render(&world, solver.simulation_step);
        hud.render(&world, &solver, dt);
        next_frame().await;
    }
}