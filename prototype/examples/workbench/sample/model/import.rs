//! Local-file policy lives in the example. Only the chosen bytes are decoded.
mod fbx;
mod glb;

use anyhow::{Context, Result, anyhow, bail, ensure};
use image::{ImageReader, Limits, RgbaImage};
use lightforest_ui::model::MeshPart;
use std::{
    collections::HashMap,
    fs::File,
    io::{Cursor, Read},
    path::Path,
    sync::Arc,
};

const FILE_LIMIT: u64 = 512 * 1024 * 1024;

pub fn read(path: &Path) -> Result<Vec<MeshPart>> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    ensure!(
        matches!(ext.as_str(), "glb" | "fbx" | "obj"),
        "Choose a GLB, FBX or OBJ file"
    );
    let file = File::open(path)?;
    ensure!(file.metadata()?.is_file(), "Choose a regular file");
    let mut bytes = Vec::new();
    file.take(FILE_LIMIT + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= FILE_LIMIT, "File exceeds 512 MiB");
    // Treat an unexpected parser panic like any other failed import.
    std::panic::catch_unwind(|| match ext.as_str() {
        "glb" => glb::decode(&bytes),
        "fbx" => fbx::decode(&bytes, ufbx::FileFormat::Fbx),
        "obj" => fbx::decode(&bytes, ufbx::FileFormat::Obj),
        _ => bail!("Unknown format"),
    })
    .map_err(|_| anyhow!("Malformed model file"))?
}

#[derive(Default)]
struct Budget {
    vertices: usize,
    faces: usize,
    pixels: u64,
    textures: HashMap<usize, Arc<RgbaImage>>,
}

impl Budget {
    fn geometry(&mut self, vertices: usize, triangles: usize) -> Result<()> {
        ensure!(
            vertices <= 4_000_000 - self.vertices && triangles <= 4_000_000 - self.faces,
            "Geometry exceeds preview limits"
        );
        self.vertices += vertices;
        self.faces += triangles;
        Ok(())
    }

    fn texture(&mut self, id: usize, data: &[u8]) -> Result<Arc<RgbaImage>> {
        if let Some(map) = self.textures.get(&id) {
            return Ok(map.clone());
        }
        let mut reader = ImageReader::new(Cursor::new(data)).with_guessed_format()?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let image = reader.decode().context("Unreadable embedded texture")?;
        self.pixels += u64::from(image.width()) * u64::from(image.height());
        ensure!(
            self.pixels <= 64 * 1024 * 1024,
            "Textures exceed preview limits"
        );
        let map = Arc::new(image.into_rgba8());
        self.textures.insert(id, map.clone());
        Ok(map)
    }
}
