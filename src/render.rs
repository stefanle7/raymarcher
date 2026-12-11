use rayon::prelude::*;

use crate::camera::Camera;
use crate::film::{Color, Film};
use crate::material::shade_pixel;
use crate::ray::Ray;
use crate::scene::Scene;

// Smallest t that counts as a hit lecture 7 slides 4 and 25
// Anything at or behind the start of the ray is ignored.
pub const T_MIN: f32 = 1e-4;

// one primary ray -> one color (lecture 6 slide 4)
fn trace(scene: &Scene, ray: &Ray) -> Color {
    match scene.hit(ray, T_MIN, f32::INFINITY) {
        Some(hit) => shade_pixel(&hit, ray, scene), // Blinn-Phong (lecture 8 slide 23)
        None => scene.background,                  // the ray missed everything
    }
}

// pseudocode turned into code from lecture 6 slide 4
// final project: n x n rays per pixel (anti-aliasing) and rayon (one image row per CPU core)
pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, n: u32) {
    let (w, h) = (film.width(), film.height());

    let rows: Vec<Vec<Color>> = (0..h)
        .into_par_iter()
        .map(|y| {
            (0..w)
                .map(|x| {
                    // ANTI ALIASING
                    // Jittered supersampling (Cook 1986): split the pixel into n x n
                    // squares, shoot one ray at a random spot in each, and average.
                    // n = 1 is one ray through the pixel center (lecture 6 slide 7).
                    let mut sum = Color::ZERO;

                    // the two for loops split the pixel into an n x n grid, 
                    // and shoot one ray at a random spot in each square
                    for j in 0..n {
                        for i in 0..n {
                            let (jx, jy) = if n == 1 { (0.5, 0.5) } else { (rand::random(), rand::random()) };
                            let s = (x as f32 + (i as f32 + jx) / n as f32) / w as f32;
                            let t = 1.0 - (y as f32 + (j as f32 + jy) / n as f32) / h as f32;

                            // shoots a ray and adds up the colors
                            sum += trace(scene, &camera.ray(s, t));
                        }
                    }
                    // average, then display gamma (screens expect a 1/2.2 power)
                    (sum / (n * n) as f32).powf(1.0 / 2.2)
                })
                .collect()
        })
        .collect();

    for (y, row) in rows.iter().enumerate() {
        for (x, color) in row.iter().enumerate() {
            film.set_pixel(x as u32, y as u32, *color); // store the result
        }
    }
}
