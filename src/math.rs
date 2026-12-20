/* Math helpers.
 */

use std::fmt;


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32
}

impl Vec2f {
    pub fn new(x: f32, y: f32) -> Vec2f {
        Vec2f {x, y}
    }

    pub fn add(self, other: Vec2f) -> Vec2f {
        Vec2f::new (self.x + other.x, self.y + other.y)
    }

    pub fn add_to(&mut self, other: Vec2f) {
        self.x += other.x;
        self.y += other.y;
    }

    pub fn sub(self, other: Vec2f) -> Vec2f {
        Vec2f::new(self.x - other.x, self.y - other.y)
    }
    
    pub fn scale (self, k: f32) -> Vec2f {
        Vec2f::new(self.x * k, self.y * k)
    }

    pub fn length(&self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn zero () -> Vec2f {
        Vec2f::new(0.0, 0.0)
    }

    pub fn dot(self, other: Vec2f) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn normalize(self) -> Vec2f {
       let len = self.length();
        if len < 1e-6 { Vec2f::zero() } else { self.scale(1.0 / len) }   
    }

}


impl fmt::Display for Vec2f {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
