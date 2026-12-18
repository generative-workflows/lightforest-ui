use anyhow::{Result, ensure};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3};
use image::RgbaImage;
use std::sync::Arc;

/// Linear RGBA, UV origin at top left. A zero normal requests flat shading.
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    pub fn new(position: [f32; 3]) -> Self {
        Self {
            position,
            normal: [0.; 3],
            uv: [0.; 2],
            color: [1.; 4],
        }
    }
}

#[derive(Clone)]
pub struct Material {
    pub color: [f32; 4],
    pub roughness: f32,
    pub metallic: f32,
    /// Embedded base color map in sRGB.
    pub texture: Option<Arc<RgbaImage>>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            color: [1.; 4],
            roughness: 0.55,
            metallic: 0.,
            texture: None,
        }
    }
}

pub struct MeshPart {
    pub vertices: Vec<Vertex>,
    /// Each group of three indices forms a triangle.
    pub indices: Vec<u32>,
    pub material: Material,
}

/// Fit every part together. Work in double precision to handle very small and
/// very large source units, and ignore unused vertices when computing the bounds.
pub fn prepare(parts: &mut [MeshPart], max_buffer: usize, max_side: u32) -> Result<usize> {
    let mut min = DVec3::splat(f64::INFINITY);
    let mut max = -min;
    let mut triangles = 0;
    for part in parts.iter() {
        let vertices = &part.vertices;
        ensure!(
            !part.indices.is_empty() && part.indices.len().is_multiple_of(3),
            "Expected triangle faces"
        );
        ensure!(
            vertices.len() <= max_buffer / size_of::<Vertex>()
                && part.indices.len() <= max_buffer / 4,
            "Mesh exceeds the GPU buffer limit"
        );
        let m = &part.material;
        ensure!(
            m.color.iter().all(|c| c.is_finite())
                && m.metallic.is_finite()
                && m.roughness.is_finite(),
            "Invalid material"
        );
        if let Some(tex) = &m.texture {
            ensure!(
                (1..=max_side).contains(&tex.width()) && (1..=max_side).contains(&tex.height()),
                "Texture exceeds the GPU size limit"
            );
        }
        for &index in &part.indices {
            let Some(v) = vertices.get(index as usize) else {
                anyhow::bail!("Face refers to a missing vertex")
            };
            let p = Vec3::from(v.position).as_dvec3();
            ensure!(
                p.is_finite()
                    && v.color
                        .iter()
                        .chain(&v.normal)
                        .chain(&v.uv)
                        .all(|x| x.is_finite()),
                "Invalid vertex"
            );
            min = min.min(p);
            max = max.max(p);
        }
        triangles += part.indices.len() / 3;
    }
    let center = (min + max) * 0.5;
    let radius = parts
        .iter()
        .flat_map(|p| {
            p.indices.iter().map(|&i| {
                Vec3::from(p.vertices[i as usize].position)
                    .as_dvec3()
                    .distance_squared(center)
            })
        })
        .fold(0., f64::max)
        .sqrt();
    ensure!(radius > 0. && radius.is_finite(), "Model has no extent");
    for part in parts {
        for v in &mut part.vertices {
            v.position = ((Vec3::from(v.position).as_dvec3() - center) / radius)
                .as_vec3()
                .to_array();
            for (c, b) in v.color.iter_mut().zip(part.material.color) {
                *c *= b;
            }
        }
    }
    Ok(triangles)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn face(x: f32) -> MeshPart {
        MeshPart {
            vertices: [[x, 0., 0.], [x, 1., 0.], [x, 0., 1.]]
                .map(Vertex::new)
                .into(),
            indices: vec![0, 1, 2],
            material: Material::default(),
        }
    }
    #[test]
    fn parts_keep_their_relative_positions() {
        let mut parts = [face(-5.), face(5.)];
        assert_eq!(prepare(&mut parts, 1024, 512).unwrap(), 2);
        assert!(parts[0].vertices[0].position[0] < -0.9);
        assert!(parts[1].vertices[0].position[0] > 0.9);
    }
    #[test]
    fn invalid_geometry_fails_before_upload() {
        let mut bad = face(0.);
        bad.indices[0] = 3;
        for mut parts in [vec![], vec![bad], vec![face(f32::NAN)]] {
            assert!(prepare(&mut parts, 1024, 512).is_err());
        }
    }
}
