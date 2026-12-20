mod constants;
mod environment;
mod math;
mod particle;
mod renderer;
mod spring;
mod world;
mod solver;
mod hud;


use macroquad::prelude::*;
use crate::{
    hud::Hud,
    particle::Particle,
    renderer::Renderer,
    solver::Solver,
    spring::Spring,
    world::World,
    math::Vec2f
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

    // Will be moved to a separate function for initialization later
    world.add_particle(
        Particle::new(0)
            .with_pos(math::Vec2f::new(screen_width() / 2.0 - 100.0, screen_height() / 2.0))
            .with_mass(100.0)
        );
        world.add_particle(
            Particle::new(1)
            .with_pos(math::Vec2f::new(screen_width() / 2.0 - 100.0 + 200.0, screen_height() / 2.0))
            .with_mass(100.0)
        );
        world.add_particle(
            Particle::new(2)
            .with_pos(math::Vec2f::new(screen_width() / 2.0, screen_height() / 2.0 - 100.0))
            .with_mass(1000.0)
    );

    let stiffness = 100000.0; // mass/s^2
    let damping = 1000.0;    // mass/s
    let rl01 = world.particles[0].pos.sub(world.particles[1].pos).length();
    let rl12 = world.particles[1].pos.sub(world.particles[2].pos).length();
    let rl02 = world.particles[0].pos.sub(world.particles[2].pos).length();

    world.add_spring(
        Spring::new(
            0,
            1,
            rl01,
            stiffness,
            damping
        )
    );
    world.add_spring(
        Spring::new(
            1,
            2,
            rl12,
            stiffness,
            damping
        )
    );
    world.add_spring(
        Spring::new(
            0,
            2,
            rl02,
            stiffness,
            damping
        )
    );

    let renderer = Renderer::new();
    let mut solver = Solver::new()
        .with_step(1.0/600.0)
        .with_bounds(Vec2f::new(300.0, 50.0), Vec2f::new(1080.0, 600.0));
    let mut hud       = Hud::new();

    let test_force_coeff = 1500.0;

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

        let dt = get_frame_time().min(0.05);   // seconds since the last frame
        accumulator += dt;
        while accumulator >= solver.simulation_step {
            solver.step(&mut world, solver.simulation_step);
            accumulator -= solver.simulation_step;
        }
        renderer.clear();
        renderer.render(&world);
        hud.render(&world, &solver, dt);
        next_frame().await;
    }
}