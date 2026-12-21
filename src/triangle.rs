use super::engine::particle::Particle;
use super::engine::spring::Spring;
use super::engine::world::World;
use super::engine::solver::Solver;
use super::engine::math::Vec2f;


#[derive(Clone, Copy)]
pub struct TriangleDesc {
    pub center: Vec2f,
    pub size: f32,
    pub mass: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Default for TriangleDesc {
    fn default() -> Self { Self { center: Vec2f::zero(), size: 1.0, mass: 100.0, stiffness: 10000.0, damping: 1000.0 } }
}

pub struct Triangle {
    pub id: usize,
    pub particles: [usize; 3],
    pub springs: [usize; 3]
}

impl Triangle {
    pub fn new(world: &mut World, desc: TriangleDesc) -> Self {
        let mass = desc.mass;
        let stiffness = desc.stiffness;
        let damping = desc.damping;

        let id: usize = world.objects.len();
        let size = desc.size;
        let center = desc.center;
    
        let pid = world.particles.len();
        
        let pos0 = Vec2f { x: center.x - size / 2.0, y: center.y + size / 3.0 };
        let p0 = Particle::new(pid)
            .with_pos(pos0)
            .with_mass(mass);
        
        let pos1 = Vec2f { x: center.x + size / 2.0, y: center.y + size / 3.0 };
        let p1 = Particle::new(pid + 1)
            .with_pos(pos1)
            .with_mass(mass);
        
        let pos2 = Vec2f { x: center.x, y: center.y - size /3.0 };
        let p2 = Particle::new(pid + 2)
            .with_pos(pos2)
            .with_mass(mass);
    
        let sid = world.springs.len();
        let rl01 = pos0.sub(pos1).length();
        let rl12 = pos1.sub(pos2).length();
        let rl02 = pos0.sub(pos2).length();
        let s0 = Spring::new(sid, pid, pid + 1, rl01, stiffness, damping);
        let s1 = Spring::new(sid + 1, pid + 1, pid + 2, rl12, stiffness, damping);
        let s2 = Spring::new(sid + 2, pid, pid + 2, rl02, stiffness, damping);

        world.add_particle(p0);
        world.add_particle(p1);
        world.add_particle(p2);
        world.add_spring(s0);
        world.add_spring(s1);
        world.add_spring(s2);
        Triangle { id, particles: [pid, pid + 1, pid + 2], springs: [sid, sid + 1, sid + 2] }
    }

    pub fn remove(&self, world: &mut World) {
        for &sid in &self.springs {
            println!("Removing spring with id: {}", sid);
            world.remove_spring(sid);
        }
        for &pid in &self.particles {
            println!("Removing particle with id: {}", pid);
            world.remove_particle(pid);
        }
        world.remove_object(self.id);
    }

}
