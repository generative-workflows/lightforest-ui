use super::Budget;
use anyhow::{Result, ensure};
use lightforest_ui::model::{Material, MeshPart, Vertex};
use ufbx::{FileFormat, LoadOpts, Node};

pub fn decode(data: &[u8], file_format: FileFormat) -> Result<Vec<MeshPart>> {
    let mut opts = LoadOpts {
        file_format,
        load_external_files: false,
        ignore_animation: true,
        generate_missing_normals: true,
        normalize_normals: true,
        target_axes: ufbx::axes_right_handed_y_up(),
        node_depth_limit: 256,
        ..Default::default()
    };
    opts.temp_allocator.memory_limit = 512 * 1024 * 1024;
    opts.result_allocator.memory_limit = 512 * 1024 * 1024;
    let scene = ufbx::load_memory(data, opts)
        .map_err(|e| anyhow::anyhow!("Invalid mesh: {}", e.description))?;
    let mut budget = Budget::default();
    let mut parts = Vec::new();
    for node in &scene.nodes {
        let Some(mesh) = &node.mesh else { continue };
        let normal = ufbx::matrix_for_normals(&node.geometry_to_world);
        let mut corners = Vec::new();
        for group in &mesh.material_parts {
            if group.num_triangles == 0 {
                continue;
            }
            ensure!(parts.len() < 4096, "Too many mesh parts");
            budget.geometry(group.num_triangles * 3, group.num_triangles)?;
            let mut vertices = Vec::with_capacity(group.num_triangles * 3);
            let mut indices = Vec::with_capacity(group.num_triangles * 3);
            for &ix in &group.face_indices {
                let face = mesh.faces[ix as usize];
                if face.num_indices < 3 {
                    continue;
                }
                let base = vertices.len() as u32;
                for j in face.index_begin..face.index_begin + face.num_indices {
                    let i = j as usize;
                    let p =
                        ufbx::transform_position(&node.geometry_to_world, mesh.vertex_position[i]);
                    let mut v = Vertex::new([p.x as f32, p.y as f32, p.z as f32]);
                    if mesh.vertex_normal.exists {
                        let n = ufbx::transform_direction(&normal, mesh.vertex_normal[i]);
                        v.normal = [n.x as f32, n.y as f32, n.z as f32];
                    }
                    if mesh.vertex_uv.exists {
                        let uv = mesh.vertex_uv[i];
                        v.uv = [uv.x as f32, 1. - uv.y as f32];
                    }
                    if mesh.vertex_color.exists {
                        let c = mesh.vertex_color[i];
                        v.color = [c.x as f32, c.y as f32, c.z as f32, c.w as f32];
                    }
                    vertices.push(v);
                }
                corners.resize((face.num_indices as usize - 2) * 3, 0);
                let count = mesh.triangulate_face(&mut corners, face) as usize;
                indices.extend(
                    corners[..count * 3]
                        .iter()
                        .map(|&i| base + (i - face.index_begin)),
                );
            }
            parts.push(MeshPart {
                vertices,
                indices,
                material: material(node, group.index as usize, &mut budget)?,
            });
        }
    }
    Ok(parts)
}

fn material(node: &Node, index: usize, budget: &mut Budget) -> Result<Material> {
    let Some(m) = node.materials.get(index) else {
        return Ok(Material::default());
    };
    let pbr = &m.pbr;
    let mut out = Material::default();
    if pbr.base_color.has_value {
        let c = pbr.base_color.value_vec4;
        out.color = [c.x as f32, c.y as f32, c.z as f32, 1.];
    }
    if pbr.roughness.has_value {
        out.roughness = pbr.roughness.value_vec4.x as f32
    }
    if pbr.metalness.has_value {
        out.metallic = pbr.metalness.value_vec4.x as f32
    }
    if let Some(tex) = &pbr.base_color.texture {
        ensure!(!tex.content.is_empty(), "FBX needs embedded textures");
        out.texture = Some(budget.texture(tex.element.element_id as usize, &tex.content)?);
    }
    Ok(out)
}
