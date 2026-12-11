use glam::Vec3;
use crate::material::Material;
use crate::shape::{Hit, Shape};
use crate::texture::{Texture, spherical_uv};
use crate::transform::Transform;


#[derive(Debug, Clone)]
pub struct Sphere {
    pub transform: Transform,
    pub material: Material,
    pub texture: Option<Texture>, 
}

impl Sphere {
    pub fn new(center: Vec3, radius: f32, material: Material) -> Self {
        Self {
            transform: Transform::new(center, Vec3::ZERO, Vec3::splat(radius)),
            material,
            texture: None,
        }
    }

    // Stage 4: wrap an image around this sphere
    pub fn with_texture(mut self, texture: Texture) -> Self {
        self.texture = Some(texture);
        self
    }
}

impl Shape for Sphere {
    // lecture 7 slide 17
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let center = self.transform.translate;
        let radius = self.transform.scale.x;

        let ec = e - center;
        let a = d.dot(d); // A
        let b = 2.0 * d.dot(ec); // B
        let c = ec.dot(ec) - radius * radius; // C
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None; // the ray misses
        }
        let sq = disc.sqrt();
        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // ...else the far root
            if t < t_min || t > t_max {
                return None;
            }
        }
        let p = e + t * d;
        let n = (p - center) / radius;

        // Stage 4 (assignment steps 1-4): hit point -> (u, v) -> texel,
        // and that texel becomes the diffuse color the Phong shader uses
        let mut material = self.material;
        if let Some(texture) = &self.texture {
            material.diffuse = texture.sample(spherical_uv(n));
        }

        Some(Hit {
            t,
            p,
            n,
            material,
            ao: 1.0, // final project: closed-form shapes have no march steps, so no occlusion
        })
    }
}