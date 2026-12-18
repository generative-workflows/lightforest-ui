//! A procedural rangefinder. All measurements are in the same local space.
use glam::{Quat, Vec3};
use lightforest_ui::model::{Material, MeshPart, Vertex};
use std::f32::consts::{FRAC_PI_2, TAU};

const BLACK: u32 = 0x252529;
const STEEL: u32 = 0xbdbcb6;
const RUBBER: u32 = 0x151619;
const GLASS: u32 = 0x163247;
const BRASS: u32 = 0xf59840;

fn part(rgb: u32) -> MeshPart {
    let channel = |shift: u8| (((rgb >> shift) & 255) as f32 / 255.).powf(2.2);
    let (roughness, metallic) = match rgb {
        STEEL | BRASS => (0.36, 0.55),
        RUBBER => (0.95, 0.),
        GLASS => (0.08, 0.68),
        _ => (0.45, 0.18),
    };
    MeshPart {
        vertices: vec![],
        indices: vec![],
        material: Material {
            color: [channel(16), channel(8), channel(0), 1.],
            roughness,
            metallic,
            texture: None,
        },
    }
}

fn grid(mesh: &mut MeshPart, w: u32, h: u32, point: impl Fn(u32, u32) -> (Vec3, Vec3)) {
    for y in 0..=h {
        for x in 0..=w {
            let (p, n) = point(x, y);
            let i = mesh.vertices.len() as u32;
            mesh.vertices.push(Vertex {
                normal: n.into(),
                ..Vertex::new(p.into())
            });
            if x > 0 && y > 0 {
                mesh.indices
                    .extend([i - w - 2, i - w - 1, i, i, i - 1, i - w - 2]);
            }
        }
    }
}

fn block(center: [f32; 3], size: [f32; 3], r: f32, color: u32) -> MeshPart {
    let mut mesh = part(color);
    let half = Vec3::from(size) * 0.5;
    let inside = half - Vec3::splat(r);
    let steps = |i, edge: f32| {
        [
            -edge,
            -edge + r * 0.5,
            -edge + r,
            edge - r,
            edge - r * 0.5,
            edge,
        ][i as usize]
    };
    for (n, u, v) in [
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
    ] {
        for side in [-1., 1.] {
            grid(&mut mesh, 5, 5, |x, y| {
                let p = n * side * half + u * steps(x, half.dot(u)) + v * steps(y, half.dot(v));
                let q = p.clamp(-inside, inside);
                let normal = (p - q).normalize();
                (Vec3::from(center) + q + normal * r, normal)
            });
        }
    }
    mesh
}

fn barrel(center: Vec3, up: bool, radius: f32, depth: f32, color: u32) -> MeshPart {
    let mut mesh = part(color);
    let turn = if up {
        Quat::from_rotation_x(-FRAC_PI_2)
    } else {
        Quat::IDENTITY
    };
    let bevel = 0.016f32.min(depth * 0.25);
    let lip = radius - bevel;
    let d = depth / 2.;
    let profile = [
        (0., -d, 0., -1.),
        (lip, -d, 0., -1.),
        (radius, -d + bevel, 1., 0.),
        (radius, d - bevel, 1., 0.),
        (lip, d, 0., 1.),
        (0., d, 0., 1.),
    ];
    grid(&mut mesh, 48, 5, |x, y| {
        let (sin, cos) = (TAU * x as f32 / 48.).sin_cos();
        let (r, z, radial, axial) = profile[y as usize];
        let dir = Vec3::new(cos, sin, 0.);
        (
            center + turn * (r * dir + Vec3::Z * z),
            turn * (dir * radial + Vec3::Z * axial),
        )
    });
    mesh
}

pub fn rangefinder() -> Vec<MeshPart> {
    let mut parts = vec![
        block([0., 0., 0.], [3.8, 2.22, 1.05], 0.13, BLACK),
        block([0., 0.83, 0.], [3.81, 0.62, 1.06], 0.09, STEEL),
        block([0., -1.03, 0.], [3.81, 0.21, 1.06], 0.065, STEEL),
        block([1.5, -0.21, 0.31], [0.78, 1.46, 0.82], 0.18, RUBBER),
        block([-1.34, 0.82, 0.54], [0.78, 0.4, 0.12], 0.048, RUBBER),
        block([-1.34, 0.82, 0.61], [0.59, 0.28, 0.05], 0.022, GLASS),
        block([-0.71, 0.82, 0.54], [0.25, 0.32, 0.07], 0.03, BLACK),
        block([-0.71, 0.82, 0.58], [0.14, 0.21, 0.04], 0.018, GLASS),
        block([0., 1.15, -0.03], [0.59, 0.09, 0.59], 0.032, BLACK),
        block([0., 1.2, -0.03], [0.4, 0.055, 0.56], 0.018, STEEL),
        block([0., 0., -0.54], [3.09, 1.69, 0.09], 0.039, RUBBER),
        block([0., 0., -0.6], [2.9, 1.51, 0.06], 0.025, GLASS),
        barrel(Vec3::new(-1.23, 1.22, 0.), true, 0.39, 0.22, BLACK),
        barrel(Vec3::new(-1.23, 1.34, 0.), true, 0.33, 0.045, STEEL),
        barrel(Vec3::new(1.47, 1.22, 0.07), true, 0.29, 0.17, BLACK),
        barrel(Vec3::new(1.47, 1.33, 0.07), true, 0.19, 0.085, BRASS),
        barrel(Vec3::new(0.8, 1.22, -0.04), true, 0.25, 0.19, STEEL),
        barrel(Vec3::new(1.48, 0.83, 0.54), false, 0.09, 0.04, 0xe84327),
    ];
    let mut z = 0.49;
    for (r, depth, color) in [
        (0.94, 0.13, BLACK),
        (0.90, 0.06, STEEL),
        (0.855, 0.06, BRASS),
        (0.84, 0.17, BLACK),
        (0.825, 0.045, STEEL),
        (0.86, 0.32, RUBBER),
        (0.83, 0.10, BLACK),
        (0.82, 0.035, STEEL),
        (0.80, 0.06, BLACK),
        (0.665, 0.023, RUBBER),
        (0.59, 0.014, 0x44464c),
        (0.57, 0.013, BLACK),
        (0.48, 0.012, GLASS),
        (0.37, 0.012, 0x101628),
        (0.24, 0.012, 0x070911),
    ] {
        parts.push(barrel(
            Vec3::new(0., -0.05, z + depth / 2.),
            false,
            r,
            depth,
            color,
        ));
        z += depth;
    }
    for (x, y, r) in [
        (-0.2, 0.17, 0.072),
        (-0.09, 0.09, 0.028),
        (0.24, -0.28, 0.036),
    ] {
        parts.push(barrel(Vec3::new(x, y, z), false, r, 0.012, 0x81baca));
    }
    parts
}
