use crate::constants::{RELATIVE_EPSILON, ABSOLUTE_EPSILON, INTEGRATION_EPSILON};
use crate::math;

pub fn approx_equal(a: f32, b: f32) -> bool {
    let diff = (a - b).abs();
    diff <= ABSOLUTE_EPSILON || diff <= RELATIVE_EPSILON * a.abs().max(b.abs())
}

pub fn approx_equal_vec2(a: math::Vec2f, b: math::Vec2f) -> bool {
    approx_equal(a.x, b.x) && approx_equal(a.y, b.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_approx_equal() {
        assert!(approx_equal(1.0, 1.0 + RELATIVE_EPSILON / 2.0));
        assert!(!approx_equal(1.0, 1.0 + RELATIVE_EPSILON * 2.0));
    }

    #[test]
    fn test_approx_equal_vec2() {
        let a = math::Vec2f { x: 1.0, y: 2.0 };
        let b = math::Vec2f { x: 1.0 + RELATIVE_EPSILON / 2.0, y: 2.0 };
        assert!(approx_equal_vec2(a, b));
    }
}
