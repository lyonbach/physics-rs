pub struct Environment {
    pub gravity: f32,  // pixel / s^2
    pub air_density: f32,  // kg / m^3
    pub restitution: f32,  // coefficient of restitution
    pub friction: f32,  // coefficient of friction
    // temperature: f32, TODO
}

impl Environment {
    pub fn new(gravity: f32, air_density: f32, restitution: f32, friction: f32) -> Self {
        Self {
            gravity,
            air_density,
            restitution,
            friction,
        }
    }

    pub fn as_moon(mut self) -> Environment {
        self.gravity = 1.62 * 10.0;  // Use ten times to make it reasonable for simulation purposes
        self.air_density = 0.0;
        self.restitution = 0.3;
        self.friction = 0.1;  // example value for moon surface
        self
    }

    pub fn as_earth(mut self) -> Environment {
        self.gravity = 9.81 * 10.0;  // Use ten times to make it reasonable for simulation purposes
        self.air_density = 1.225;
        self.restitution = 0.6;  // example value for earth surface
        self.friction = 0.5;  // example value for earth surface
        self
    }

}
