#![allow(dead_code)] // some stage 4 helpers (earth texture, camera basis) aren't used by the fractal demo

mod camera;
mod film;
mod fractal;
mod material;
mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod texture;
mod transform;

use std::time::Instant;

use glam::{Vec3, vec3};

use camera::Camera;
use film::Film;
use fractal::{Fractal, Kind};
use material::Material;
use plane::Plane;
use render::render;
use scene::Scene;
use shape::Shape;

// final project: 3D fractals by ray marching, on top of my stage 4 ray tracer.
//   cargo run --release              renders every image into output/
//   cargo run --release -- hero      or just one of: hero, floor, bug, zoom, zoom-menger
//   cargo run --release -- zoom (insert number of frames zoom)
//   cargo run --release -- zoom-menger (insert number of frames zoom)

const W: u32 = 1920;
const H: u32 = 1080;

fn main() {

    // used claude to generate syntax for path
    let args: Vec<String> = std::env::args().collect();
    let only = args.get(1).map(String::as_str);
    let want = |name: &str| only.is_none() || only == Some(name);
    std::fs::create_dir_all("output/zoom").expect("failed to create output folder");

    if want("hero") {
        save("output/hero.png", &bulb_scene(0.5), &bulb_camera(), 3);
        save("output/hero_menger.png", &menger_scene(), &menger_camera(), 3);
    }
    if want("floor") {
        // the two before/after pairs, same scene and camera, one change each
        save("output/floor.png", &floor_scene(8.0), &floor_camera(), 3); // soft shadows + anti-aliasing
        save("output/floor_hard_shadows.png", &floor_scene(0.0), &floor_camera(), 3); // hard shadows
        save("output/floor_no_aa.png", &floor_scene(8.0), &floor_camera(), 1); // 1 ray per pixel
    }
    if want("bug") {
        // forgot the 0.5 in the Mandelbulb estimate (fixed version: hero.png)
        save("output/bug_overstep.png", &bulb_scene(1.0), &bulb_camera(), 3);
    }
    let frames = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(6);
    if want("zoom") {
        // find the target: march one ray from the hero camera toward the top of the bulb
        let eye = vec3(1.6, 1.4, -2.9);
        let bulb = Fractal::new(Kind::Mandelbulb, Vec3::ZERO, 1.0, clay());
        let target = bulb.hit(eye, vec3(0.25, 0.55, -0.2) - eye, 0.0, 100.0).expect("missed the bulb").p;
        zoom(&bulb_scene(0.5), eye, target, frames, "zoom");
    }
    if want("zoom-menger") {
        // (0.5, 0.5) on the front face is never inside a hole at any level
        // (0.75 in base 3 is 0.2020..., it never lands in a middle third), so it stays solid
        zoom(&menger_scene(), vec3(2.8, 2.0, -3.9), vec3(0.5, 0.5, -1.0), frames, "zoom_menger");
    }
}

// render with n x n rays per pixel, save, and print how long it took
fn save(path: &str, scene: &Scene, camera: &Camera, n: u32) {
    let mut film = Film::new(W, H);
    let start = Instant::now();
    render(scene, camera, &mut film, n);
    film.save(path);
    println!("saved {path} ({} rays per pixel, {:.1} s)", n * n, start.elapsed().as_secs_f32());
}

fn clay() -> Material {
    Material::new(vec3(0.93, 0.91, 0.87), Vec3::splat(0.25), 40.0)
}

fn brass() -> Material {
    Material::new(vec3(0.85, 0.70, 0.50), Vec3::splat(0.2), 30.0)
}

// my plane from stage 3, as a grey floor at y = -1
fn floor() -> Plane {
    Plane::new(vec3(0.0, -1.0, 0.0), Vec3::Y, Material::new(Vec3::splat(0.55), Vec3::ZERO, 1.0))
}

fn bulb_camera() -> Camera {
    Camera::new(vec3(1.6, 1.4, -2.9), Vec3::ZERO, Vec3::Y, 40.0, W as f32 / H as f32)
}

// the hero: one Mandelbulb, a warm key light and a cool fill light.
// half = 0.5 is correct; half = 1.0 is the overstepping bug
fn bulb_scene(half: f32) -> Scene {
    let mut scene = Scene::new(vec3(0.11, 0.10, 0.13), vec3(0.30, 0.31, 0.36));
    let mut bulb = Fractal::new(Kind::Mandelbulb, Vec3::ZERO, 1.0, clay());
    bulb.half = half;
    scene.add_shape(Box::new(bulb));
    scene.add_light(vec3(-5.0, 7.0, -4.0), vec3(1.05, 0.96, 0.84));
    scene.add_light(vec3(6.0, 1.0, -3.0), vec3(0.22, 0.27, 0.36));
    scene
}

fn floor_camera() -> Camera {
    Camera::new(vec3(0.0, 2.0, -6.0), vec3(0.0, -0.3, 0.0), Vec3::Y, 40.0, W as f32 / H as f32)
}

// Mandelbulb and Menger sponge on a floor. soft = 0 gives hard shadows
fn floor_scene(soft: f32) -> Scene {
    let mut scene = Scene::new(vec3(0.30, 0.32, 0.38), vec3(0.28, 0.30, 0.36));
    let mut bulb = Fractal::new(Kind::Mandelbulb, vec3(-1.4, -0.05, 0.0), 0.9, clay());
    let mut sponge = Fractal::new(Kind::Menger, vec3(1.5, -0.28, 0.3), 0.75, brass());
    bulb.soft = soft;
    sponge.soft = soft;
    scene.add_shape(Box::new(bulb));
    scene.add_shape(Box::new(sponge));
    scene.add_shape(Box::new(floor()));
    scene.add_light(vec3(-6.0, 8.0, -5.0), vec3(0.95, 0.88, 0.78));
    scene.add_light(vec3(7.0, 3.0, -6.0), vec3(0.20, 0.24, 0.30));
    scene
}

fn menger_camera() -> Camera {
    Camera::new(vec3(2.8, 2.0, -3.9), vec3(0.0, -0.2, 0.0), Vec3::Y, 40.0, W as f32 / H as f32)
}

// the sponge's hero: one big Menger sponge sitting on the floor, looking at a corner
fn menger_scene() -> Scene {
    let mut scene = Scene::new(vec3(0.30, 0.32, 0.38), vec3(0.28, 0.30, 0.36));
    scene.add_shape(Box::new(Fractal::new(Kind::Menger, Vec3::ZERO, 1.0, brass())));
    scene.add_shape(Box::new(floor()));
    scene.add_light(vec3(-5.0, 7.0, -4.0), vec3(0.95, 0.88, 0.78));
    scene.add_light(vec3(6.0, 2.0, -5.0), vec3(0.20, 0.24, 0.30));
    scene
}

// The camera flies from eye toward target, from 100% of the distance down to 3%.
// Hits are "within a pixel", so finer detail appears as it gets closer.
// Used for both the Mandelbulb zoom and the Menger sponge zoom.

// claude helped me with the math for the camera's position
// along the line from eye to target, and the formula for f = i / (frames - 1)
fn zoom(scene: &Scene, eye: Vec3, target: Vec3, frames: u32, name: &str) {
    // a few frames go in the repo; long runs for the video stay out of git
    let folder = if frames > 6 { "output/video".to_string() } else { format!("output/{name}") };
    std::fs::create_dir_all(&folder).expect("failed to create output folder");
    for i in 0..frames {
        let f = i as f32 / (frames - 1).max(1) as f32;
        let camera_eye = target + (eye - target) * 0.01f32.powf(f);
        let camera = Camera::new(camera_eye, target, Vec3::Y, 40.0, W as f32 / H as f32);
        save(&format!("{folder}/{name}_{i:03}.png"), scene, &camera, 2);
    }
}
