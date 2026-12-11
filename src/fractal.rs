use glam::{Vec3, vec3};

use crate::material::Material;
use crate::shape::{Hit, Shape};

// final project: 3D fractals drawn by ray marching (sphere tracing, Hart 1996).
//
// A fractal has no formula for t like the sphere in lecture 7. What it has is a
// distance estimate: a number that is never MORE than the distance from p to the
// surface. So a ray can always step that far without passing through anything.
// Step, test, step again until the ray is within a pixel of the surface.

const MAX_STEPS: u32 = 300; // step cap
const MAX_DIST: f32 = 50.0; // give up after going this far
const PIXEL: f32 = 0.0007; // one pixel at distance 1: 2 tan(40 deg / 2) / 1080 rows

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Sphere, 
    Mandelbulb,
    Menger,
}

pub struct Fractal {
    pub kind: Kind, // sphere, Mandelbulb, Menger sponge
    pub center: Vec3,
    pub size: f32,
    pub material: Material,
    pub soft: f32, // soft shadow sharpness k (smaller = softer); 0 = hard shadows
    pub half: f32, // the 0.5 in the Mandelbulb estimate
}

impl Fractal {
    pub fn new(kind: Kind, center: Vec3, size: f32, material: Material) -> Self {
        Self { kind, center, size, material, soft: 8.0, half: 0.5 }
    }

    // distance from a world point to the surface, and the orbit trap (0..1) for color
    fn estimate(&self, p: Vec3) -> (f32, f32) {
        let q = (p - self.center) / self.size; // into the fractal's own space
        let (d, trap) = match self.kind {
            Kind::Sphere => (q.length() - 1.0, 1.0),
            Kind::Mandelbulb => mandelbulb(q, self.half),
            Kind::Menger => (menger(q), 1.0),
        };
        (d * self.size, trap) // scaling the shape scales every distance the same way
    }

    fn distance(&self, p: Vec3) -> f32 {
        self.estimate(p).0
    }

    // SPHERE TRACING. dir is unit length. Returns (t, steps taken) on a hit.
    // Hit = closer than one pixel at this distance, so the picture shows detail
    // down to the pixel: move the camera in and finer detail appears.
    fn march(&self, e: Vec3, dir: Vec3, t_min: f32, t_max: f32) -> Option<(f32, u32)> {
        let mut t = t_min;
        for step in 0..MAX_STEPS {
            let d = self.distance(e + t * dir);
            if d < (t * PIXEL).max(1e-5) {
                return Some((t, step));
            }
            t += d; // the safe step
            if t > t_max {
                return None; // went past everything: miss
            }
        }
        None // step cap
    }

    // normal = gradient of the distance field, by central differences
    fn normal(&self, p: Vec3, h: f32) -> Vec3 {
        let (x, y, z) = (Vec3::X * h, Vec3::Y * h, Vec3::Z * h);
        vec3(
            self.distance(p + x) - self.distance(p - x),
            self.distance(p + y) - self.distance(p - y),
            self.distance(p + z) - self.distance(p - z),
        )
        .normalize()
    }
}

// a fractal is just another Shape, so my scene, Blinn-Phong shader and lights work on it
impl Shape for Fractal {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let len = d.length(); // camera rays are not unit length (camera.rs)
        let dir = d / len;
        let (t, steps) = self.march(e, dir, t_min * len, (t_max * len).min(MAX_DIST))?;
        let p = e + t * dir;

        // color from the iteration orbit (procedural color, lecture 14):
        // deep orbit = dark brown, shallow orbit = the material's color
        let (_, trap) = self.estimate(p);
        let mut material = self.material;
        material.diffuse = vec3(0.42, 0.24, 0.16).lerp(self.material.diffuse, trap);

        Some(Hit {
            t: t / len,
            p,
            n: self.normal(p, (t * PIXEL).max(1e-5)),
            material,
            // ambient occlusion from the step count: a ray that squeezes into a
            // crack takes many tiny steps, so that spot gets less ambient light
            ao: (1.0 - steps as f32 / 60.0).max(0.0),
        })
    }

    // shadow ray, marched too. Also keep the closest near miss: passing close to
    // the surface (small h) far from the start (big t) means partly shadowed.
    // light = min(k * h / t) gives soft shadows; k = 0 gives the hard yes/no of lecture 9.
    fn visibility(&self, e: Vec3, dir: Vec3, t_min: f32, t_max: f32) -> f32 {
        let mut light: f32 = 1.0;
        let mut t = t_min;
        for _ in 0..MAX_STEPS {
            let h = self.distance(e + t * dir);
            if h < 1e-4 {
                return 0.0; // blocked
            }
            if self.soft > 0.0 {
                light = light.min(self.soft * h / t);
            }
            t += h;
            if t > t_max {
                return light; // got past: lit or partly lit
            }
        }
        0.0 // out of steps while crawling along the surface: call it blocked
    }
}

// Power-8 Mandelbulb: z -> z^8 + c, where "z to the 8th" in spherical coordinates
// is r -> r^8 and both angles * 8. The running derivative dr gives the distance
// estimate 0.5 ln(r) r / dr. Returns (distance, orbit trap).
// half should be 0.5. With 1.0 (my bug: forgot the 0.5) the estimate is too big,
// so steps jump into or through the surface: holes and wrong colors.
fn mandelbulb(c: Vec3, half: f32) -> (f32, f32) {
    if c.length() > 2.0 {
        return (c.length() - 1.2, 1.0); // far away: the whole bulb fits in radius 1.2
    }
    let mut z = c;
    let mut dr = 1.0;
    let mut r = 0.0;
    let mut trap = f32::MAX; // closest the orbit gets to the center
    for _ in 0..16 {
        r = z.length();
        if r > 2.0 {
            break; // escaped
        }
        let theta = (z.y / r).clamp(-1.0, 1.0).acos() * 8.0; // y is up
        let phi = z.z.atan2(z.x) * 8.0;
        dr = 8.0 * r.powi(7) * dr + 1.0;
        z = r.powi(8) * vec3(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin()) + c;
        trap = trap.min(z.length());
    }
    // on the surface the trap lands between ~0.7 and 1.0; stretch that to 0..1
    (half * r.ln() * r / dr, ((trap - 0.7) / 0.3).clamp(0.0, 1.0))
}

// Menger sponge: a cube with a cross-shaped hole through the middle, repeated at
// 1/3 the size each level. Carving a hole is max(solid, -hole) (Hart 1996).
// 8 levels: holes smaller than a pixel just get stepped over, so the deep levels
// only show up when the camera zooms in.
fn menger(p: Vec3) -> f32 {
    let q = p.abs() - Vec3::ONE;
    let mut d = q.max(Vec3::ZERO).length() + q.max_element().min(0.0); // the starting cube
    let mut s = 1.0;
    for _ in 0..8 {
        let a = p * s - 2.0 * (p * s / 2.0).floor() - Vec3::ONE; // fold every cell onto one cell
        s *= 3.0;
        let r = (Vec3::ONE - 3.0 * a.abs()).abs();
        let cross = r.x.max(r.y).min(r.y.max(r.z)).min(r.z.max(r.x)) - 1.0; // 3 square bars
        d = d.max(cross / s);
    }
    d
}

// claude syntax 
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sphere::Sphere;

    #[test] // declaration goal 1: the marched sphere lands where the closed-form sphere does
    fn marched_sphere_matches_analytic_sphere() {
        let m = Material::new(Vec3::ONE, Vec3::ZERO, 1.0);
        let marched = Fractal::new(Kind::Sphere, Vec3::ZERO, 1.0, m);
        let exact = Sphere::new(Vec3::ZERO, 1.0, m);
        let e = vec3(0.3, 0.2, -5.0);
        for d in [Vec3::Z, vec3(-0.05, -0.03, 1.0), vec3(0.1, 0.12, 2.0)] {
            let a = exact.hit(e, d, 1e-4, f32::INFINITY).unwrap();
            let b = marched.hit(e, d, 1e-4, f32::INFINITY).unwrap();
            assert!((a.t - b.t).abs() < 1e-2 && a.n.dot(b.n) > 0.999);
        }
    }
}
