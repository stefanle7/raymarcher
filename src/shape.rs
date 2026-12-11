use glam::Vec3;

use crate::material::Material;

// What a hit test returns: everything the shader needs
// (t, p, n from lecture 7 slide 5)
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f32,             // ray parameter at the hit
    pub p: Vec3,            // hit point = e + t * d
    pub n: Vec3,            // unit surface normal at p
    pub material: Material, // added this myself
    pub ao: f32,            // final project: ambient occlusion, 1 = open, 0 = buried (analytic shapes use 1)
}

// final project: Send + Sync so rayon can share the scene between threads
pub trait Shape: Send + Sync {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit>;

    // final project: how much light gets through a shadow ray, 0 = blocked, 1 = clear.
    // The default is the hard shadow test from lecture 9 slide 10: any hit blocks the light.
    // Ray-marched shapes override this to get soft shadows.
    fn visibility(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> f32 {
        if self.hit(e, d, t_min, t_max).is_some() {
            0.0
        } else {
            1.0
        }
    }
}
