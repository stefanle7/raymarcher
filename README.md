# Raymarcher

# 3D Fractals by Ray Marching

CS 116A final project

Fractals have no triangles and no formula to solve for `t`, so each ray
**steps forward by a distance estimate until it lands on the surface**
(sphere tracing). I added this to my stage 4 Rust ray tracer: a fractal is just
another `Shape`, so my camera, Blinn-Phong shader, lights and shadow rays work
on it unchanged.

## Demo and Images
[Images](https://photos.app.goo.gl/XSGWhdUXSYe68Fgt5)

[Demo](https://youtu.be/_8LbnBt_meU)

## Build and run

Needs Rust 1.85 or newer. From a clean clone:

```bash
cargo run --release
```

That writes every image into `output/` in a few minutes on an Apple M2.
Or render one group: `cargo run --release -- hero` (both hero images; also
`floor`, `bug`, `zoom`, `zoom-menger`). `cargo test` checks that a ray-marched sphere lands where my
closed-form sphere does.


```bash
cargo run --release -- zoom 12
```

The same works for the sponge: `cargo run --release -- zoom-menger 10`

## Where the technique lives

| file | what |
|---|---|
| [`src/fractal.rs`](src/fractal.rs) | **all of the ray marching**: `march` (sphere tracing), `normal` (central differences), AO from the step count, `visibility` (soft shadows), `mandelbulb`, `menger` |
| [`src/main.rs`](src/main.rs) | the scenes and the images |
| [`src/shape.rs`](src/shape.rs), [`src/scene.rs`](src/scene.rs), [`src/material.rs`](src/material.rs) | small changes to my stage 4 code: hits carry an AO value, and shadows are a 0..1 fraction instead of yes/no |

Everything else (`camera.rs`, `film.rs`, `ray.rs`, `sphere.rs`, `texture.rs`,
`transform.rs`) is my stage 4 ray tracer; `plane.rs` is from stage 3.

## Lectures it builds on

- **Refraction**: the step-and-test loop. Sphere tracing replaces "solve once
  for t" with "step, test, step again".
- **Sampling**: jittered supersampling, needed on a surface with detail below
  one pixel.
- **Texture mapping (procedural textures)**: the color comes from a number
  produced by the fractal's iteration (the orbit trap).
- First half, reused: camera, ray-tracing loop, sphere and plane intersection,
  Blinn-Phong shading, shadow rays.

## How it works

- **Sphere tracing.** `distance(p)` is never more than the real distance to the
  surface, so `t += distance(e + t d)` can never jump through it. Stop when the
  distance is under one pixel at that range (hit), past 50 units (miss), or
  after 300 steps. Because "hit" means "within one pixel", moving the camera
  closer shows finer detail: the zoom sequence.
- **Mandelbulb.** Iterate `z -> z^8 + c` in spherical coordinates (r to the 8th,
  both angles times 8), keep the running derivative `dr = 8 r^7 dr + 1`, and
  estimate the distance as `0.5 ln(r) r / dr`.
- **Menger sponge** (stretch). A cube with a cross carved out, repeated at a
  third of the size each level. Carving is `max(solid, -hole)`.
- **Normals**: the gradient of the distance field by central differences.
- **Ambient occlusion**: rays that slip into cracks take many small steps, so
  `ao = 1 - steps / 60` dims the ambient light there.
- **Soft shadows** (stretch). The shadow ray is marched too, keeping
  `min(k h / t)`: how close it passed to the surface compared with how far it
  had gone. `k = 8`; `k = 0` gives hard shadows.
- **Anti-aliasing** (stretch). Each pixel is split into 3 x 3 squares with one
  ray at a random spot in each, then averaged (Cook 1986).

**Zoom sequence.** The camera moves toward one point on the bulb, from 100%
of the distance down to ~1% (hard coded). New detail appears in every frame.

**Menger sponge zoom.** Same camera move toward a point on the sponge's front
face.

## References

1. J. C. Hart. "Sphere tracing: a geometric method for the antialiased ray
   tracing of implicit surfaces." *The Visual Computer* 12(10):527–545, 1996.
   https://doi.org/10.1007/s003710050084
   - **What it says:** if a function never overestimates the distance to a
     surface, a ray can safely step forward by that distance, again and again,
     until it reaches the surface. Shapes can be combined with min/max.
   - **Where I use it:** `march` and `visibility` in `src/fractal.rs` (the step
     loop); the bug image (an overestimate breaks the rule); `menger` carves
     holes with `max`. My stop distance grows with `t` so it is one pixel wide,
     which is the paper's link between sphere tracing and cone tracing.
2. J. C. Hart, D. J. Sandin and L. H. Kauffman. "Ray tracing deterministic 3-D
   fractals." *ACM SIGGRAPH Computer Graphics* 23(3):289–296, 1989
   (SIGGRAPH '89). https://doi.org/10.1145/74334.74363
   - **What it says:** 3D fractals made by repeating `z -> z^2 + c` can be ray
     traced with a distance estimate built from `|z|`, `ln|z|` and the
     derivative of `z`, tracked alongside `z` while iterating.
   - **Where I use it:** `mandelbulb` in `src/fractal.rs` uses the same
     estimate, `0.5 ln(r) r / dr`, with the derivative `dr` tracked during the
     loop (for power 8 the update becomes `8 r^7 dr + 1`).
3. R. L. Cook. "Stochastic sampling in computer graphics." *ACM Transactions on
   Graphics* 5(1):51–72, 1986. https://doi.org/10.1145/7529.8927
   - **What it says:** sampling each pixel at random (jittered) positions
     instead of a regular grid turns jagged aliasing into fine noise, which
     averaging several samples per pixel smooths out.
   - **Where I use it:** `render` in `src/render.rs`: n x n sub-squares per
     pixel, one random sample in each, averaged.
