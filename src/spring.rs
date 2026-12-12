pub struct Spring {
    pub particle_a: usize,
    pub particle_b: usize,
    pub rest_length: f32,
    pub stiffness: f32,  // k
    pub damping: f32     // c
}

impl Spring {
    pub fn new(particle_a: usize, particle_b: usize, rest_length: f32, stiffness: f32, damping: f32) -> Self {
        Spring {
            particle_a,
            particle_b,
            rest_length,
            stiffness,
            damping
        }
    }

}
