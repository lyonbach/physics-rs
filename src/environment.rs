pub struct Environment {
    pub gravity: f32,  // pixel / s^2
    pub air_density: f32,  // kg / m^3
    // temperature: f32, TODO
}

impl Environment {
    pub fn new(gravity: f32, air_density: f32) -> Self {
        Self {
            gravity,
            air_density,
        }
    }

    pub fn as_moon(mut self) -> Environment {
        self.gravity = 1.62 * 10.0;  // Use ten times to make it reasonable for simulation purposes
        self.air_density = 0.0;
        self
    }

    pub fn as_earth(mut self) -> Environment {
        self.gravity = 9.81 * 10.0;  // Use ten times to make it reasonable for simulation purposes
        self.air_density = 1.225;
        self
    }
}
