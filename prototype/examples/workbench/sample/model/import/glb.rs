use super::Budget;
use anyhow::{Context, Result, bail, ensure};
use glam::{Mat3, Mat4, Vec3};
use gltf::{
    Gltf, Primitive, Semantic,
    accessor::{
        DataType::{F32, U8, U16, U32},
        Dimensions::{Scalar, Vec2, Vec3 as Triple, Vec4},
    },
    buffer, image,
    mesh::Mode,
};
use lightforest_ui::model::{Material, MeshPart, Vertex};
use std::collections::HashSet;

pub fn decode(bytes: &[u8]) -> Result<Vec<MeshPart>> {
    let file = Gltf::from_slice(bytes).context("Invalid GLB")?;
    let data = file.blob.as_deref().context("No embedded geometry")?;
    ensure!(
        file.buffers()
            .all(|b| matches!(b.source(), buffer::Source::Bin) && b.length() <= data.len()),
        "GLB needs embedded buffers"
    );
    ensure!(
        file.images()
            .all(|i| matches!(i.source(), image::Source::View { .. })),
        "GLB needs embedded image buffers"
    );
    // The typed readers assume valid strides and element widths.
    for v in file.views() {
        ensure!(
            v.offset().saturating_add(v.length()) <= data.len(),
            "Invalid buffer view"
        );
    }
    for a in file.accessors() {
        let view = a.view().context("Missing buffer view")?;
        let stride = view.stride().unwrap_or(a.size());
        ensure!(
            a.sparse().is_none() && a.count() > 0 && stride >= a.size(),
            "Invalid or sparse accessor"
        );
        let end = a
            .offset()
            .saturating_add((a.count() - 1).saturating_mul(stride))
            .saturating_add(a.size());
        ensure!(end <= view.length(), "Accessor outside buffer view");
    }
    let scene = file
        .default_scene()
        .or_else(|| file.scenes().next())
        .context("Missing GLB scene")?;
    let mut stack = scene
        .nodes()
        .map(|node| (node, Mat4::IDENTITY))
        .collect::<Vec<_>>();
    let mut seen = HashSet::new();
    let mut budget = Budget::default();
    let mut parts = Vec::new();
    while let Some((node, parent)) = stack.pop() {
        ensure!(seen.insert(node.index()), "Cyclic or repeated GLB node");
        let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        stack.extend(node.children().map(|child| (child, world)));
        if let Some(mesh) = node.mesh() {
            for p in mesh.primitives() {
                ensure!(parts.len() < 4096, "Too many mesh parts");
                parts.push(part(p, world, data, &mut budget)?);
            }
        }
    }
    Ok(parts)
}

fn part(p: Primitive<'_>, world: Mat4, data: &[u8], budget: &mut Budget) -> Result<MeshPart> {
    let count = p
        .get(&Semantic::Positions)
        .context("Missing positions")?
        .count();
    for (key, a) in p.attributes() {
        let valid = match key {
            Semantic::Positions | Semantic::Normals => {
                matches!((a.data_type(), a.dimensions()), (F32, Triple))
            }
            Semantic::TexCoords(_) => {
                matches!((a.data_type(), a.dimensions()), (U8 | U16 | F32, Vec2))
            }
            Semantic::Colors(_) => matches!(
                (a.data_type(), a.dimensions()),
                (U8 | U16 | F32, Triple | Vec4)
            ),
            _ => true,
        };
        ensure!(valid && a.count() == count, "Unsupported vertex attribute");
    }
    if let Some(a) = p.indices() {
        ensure!(
            matches!((a.data_type(), a.dimensions()), (U8 | U16 | U32, Scalar)),
            "Unsupported index type"
        );
    }
    let reader = p.reader(|_| Some(data));
    let positions = reader.read_positions().context("Missing positions")?;
    let n = p.indices().map_or(positions.len(), |a| a.count());
    let mode = p.mode();
    let count = match mode {
        Mode::Triangles => n / 3,
        Mode::TriangleStrip | Mode::TriangleFan => n.saturating_sub(2),
        _ => bail!("Expected triangle geometry"),
    };
    budget.geometry(positions.len(), count)?;
    let mut vertices: Vec<_> = positions
        .map(|pos| Vertex::new(world.transform_point3(Vec3::from(pos)).into()))
        .collect();
    if let Some(normals) = reader.read_normals() {
        let matrix = Mat3::from_mat4(world).inverse().transpose();
        for (v, n) in vertices.iter_mut().zip(normals) {
            v.normal = (matrix * Vec3::from(n)).normalize_or_zero().into();
        }
    }
    if let Some(colors) = reader.read_colors(0) {
        for (v, color) in vertices.iter_mut().zip(colors.into_rgba_f32()) {
            v.color = color;
        }
    }
    let pbr = p.material().pbr_metallic_roughness();
    let texture = if let Some(info) = pbr.base_color_texture() {
        let coords = reader
            .read_tex_coords(info.tex_coord())
            .context("Missing UVs")?;
        for (v, uv) in vertices.iter_mut().zip(coords.into_f32()) {
            v.uv = uv;
        }
        let source = info.texture().source();
        let image::Source::View { view, .. } = source.source() else {
            bail!("Missing embedded texture")
        };
        let offset = view.offset();
        let bytes = data
            .get(offset..offset.saturating_add(view.length()))
            .context("Invalid image range")?;
        Some(budget.texture(source.index(), bytes)?)
    } else {
        None
    };
    let material = Material {
        color: pbr.base_color_factor(),
        roughness: pbr.roughness_factor(),
        metallic: pbr.metallic_factor(),
        texture,
    };
    let raw: Vec<_> = match reader.read_indices() {
        Some(indices) => indices.into_u32().collect(),
        None => {
            ensure!(p.indices().is_none(), "Cannot read indices");
            (0..vertices.len() as u32).collect()
        }
    };
    let indices = if mode == Mode::Triangles {
        raw
    } else {
        raw.windows(3)
            .enumerate()
            .flat_map(|(i, w)| match mode {
                Mode::TriangleFan => [raw[0], w[1], w[2]],
                _ if i % 2 == 1 => [w[1], w[0], w[2]],
                _ => [w[0], w[1], w[2]],
            })
            .collect()
    };
    Ok(MeshPart {
        vertices,
        indices,
        material,
    })
}
