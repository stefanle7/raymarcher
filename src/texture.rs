use std::f32::consts::{PI, TAU};
use glam::{Vec2, Vec3};
use crate::film::Color;

#[derive(Debug, Clone)]
pub struct Texture {
    width: u32,
    height: u32,
    pixels: Vec<Color>, 
}

impl Texture {
    // read a .jpg and turn every 0..255 pixel into a 0..1 color
    pub fn load(path: &str) -> Self {

        // used claude to generate syntax for this img variable
        let img = image::open(path).expect("failed to open texture").to_rgb8();
        // takes in image dimensions as the width and height
        let (width, height) = img.dimensions();
        let pixels = img
            .pixels()
            .map(|p| Color::new(p[0] as f32, p[1] as f32, p[2] as f32) / 255.0)
            .collect();
        Self { width, height, pixels }
    }

    // nearest-texel lookup (lecture 13): scale (u, v) up to a pixel and read it
    // v = 0 is the top row, which is where the image file starts, so no flip needed
    pub fn sample(&self, uv: Vec2) -> Color {
        let x = ((uv.x * self.width as f32) as u32).min(self.width - 1); // min: u = 1.0 would be one past the end
        let y = ((uv.y * self.height as f32) as u32).min(self.height - 1);
        self.pixels[(y * self.width + x) as usize]
    }
}

// lecture 14 slide 8: hit point on a sphere -> (u, v)
// n = unit vector from the sphere's center to the hit point
// im using the sphere function, so spherical_uv
pub fn spherical_uv(n: Vec3) -> Vec2 {
    let phi = (-n.z).atan2(n.x).rem_euclid(TAU); // angle around the sphere (longitude), 0..2pi
    let theta = n.y.clamp(-1.0, 1.0).acos(); // angle from the north pole (latitude), 0..pi
    Vec2::new(phi / TAU, theta / PI) // both scaled to 0..1
}


// used claude to generate some tests
#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-5;

    #[test] // north pole is the top row of the image, south pole the bottom
    fn poles_map_to_top_and_bottom() {
        assert!(spherical_uv(Vec3::Y).y.abs() < EPS);
        assert!((spherical_uv(-Vec3::Y).y - 1.0).abs() < EPS);
    }

    #[test] // equator is the middle row
    fn equator_is_middle_row() {
        assert!((spherical_uv(Vec3::X).y - 0.5).abs() < EPS);
    }

    #[test] // the side facing -z is u = 0.25, which is the Americas on the Earth map
    fn minus_z_is_quarter_of_the_way_across() {
        assert!((spherical_uv(-Vec3::Z).x - 0.25).abs() < EPS);
    }
}
