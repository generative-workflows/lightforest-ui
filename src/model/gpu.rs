//! The host can reuse one device across documents. A Model shares immutable
//! GPU buffers. Camera uniforms and output textures belong to each viewport.
mod target;

use super::{MeshPart, mesh};
use anyhow::{Result, bail};
use bytemuck::cast_slice;
use image::RgbaImage;
use std::{collections::HashMap, sync::Arc};
use wgpu::{
    self as gpu,
    util::{BufferInitDescriptor, DeviceExt},
};

pub use target::Target;

const COLOR: gpu::TextureFormat = gpu::TextureFormat::Bgra8Unorm;
const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth24Plus;
const SAMPLES: u32 = 4;

/// A shared GPU device and pipeline. Cheap to clone.
#[derive(Clone)]
pub struct Renderer(Arc<Engine>);

struct Engine {
    device: gpu::Device,
    queue: gpu::Queue,
    pipeline: gpu::RenderPipeline,
    sampler: gpu::Sampler,
}

/// Immutable uploaded parts. Clone the handle to inspect the same model in several views.
#[derive(Clone)]
pub struct Model(Arc<Scene>);

struct Scene {
    renderer: Renderer,
    parts: Vec<(gpu::BindGroup, u32)>,
    triangles: usize,
}

impl Model {
    pub fn triangle_count(&self) -> usize {
        self.0.triangles
    }
    pub fn part_count(&self) -> usize {
        self.0.parts.len()
    }
}

impl PartialEq for Model {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Renderer {
    /// Create once off the UI thread. The returned renderer is cheap to clone.
    pub async fn new() -> Result<Self> {
        let adapter = gpu::Instance::default()
            .request_adapter(&Default::default())
            .await?;
        let (device, queue) = adapter.request_device(&Default::default()).await?;
        let scope = device.push_error_scope(gpu::ErrorFilter::Validation);
        let shader = device.create_shader_module(gpu::include_wgsl!("mesh.wgsl"));
        let pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some("Lightforest model"),
            layout: None,
            vertex: gpu::VertexState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: Some(gpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(gpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: gpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(gpu::FragmentState {
                module: &shader,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(COLOR.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        if let Some(error) = scope.pop().await {
            bail!("{error}")
        }
        let sampler = device.create_sampler(&gpu::SamplerDescriptor {
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            address_mode_u: gpu::AddressMode::Repeat,
            address_mode_v: gpu::AddressMode::Repeat,
            ..Default::default()
        });
        Ok(Self(Arc::new(Engine {
            device,
            queue,
            pipeline,
            sampler,
        })))
    }

    /// Upload a static model. Parts must be in a common, Y-up coordinate space.
    pub fn upload(&self, mut parts: Vec<MeshPart>) -> Result<Model> {
        let engine = &self.0;
        let limits = engine.device.limits();
        let triangles = mesh::prepare(
            &mut parts,
            limits.max_storage_buffer_binding_size as usize,
            limits.max_texture_dimension_2d,
        )?;
        let mut maps = HashMap::new();
        let white = Arc::new(RgbaImage::from_pixel(1, 1, image::Rgba([255; 4])));
        let groups = parts
            .iter()
            .map(|p| {
                let map = p.material.texture.as_ref().unwrap_or(&white);
                let texture = maps
                    .entry(Arc::as_ptr(map))
                    .or_insert_with(|| engine.texture(map));
                (engine.group(p, texture), p.indices.len() as u32)
            })
            .collect();
        Ok(Model(Arc::new(Scene {
            renderer: self.clone(),
            parts: groups,
            triangles,
        })))
    }
}

impl Engine {
    fn texture(&self, image: &RgbaImage) -> gpu::TextureView {
        let size = gpu::Extent3d {
            width: image.width(),
            height: image.height(),
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&gpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format: gpu::TextureFormat::Rgba8UnormSrgb,
            usage: gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.queue.write_texture(
            texture.as_image_copy(),
            image,
            gpu::TexelCopyBufferLayout {
                bytes_per_row: Some(image.width() * 4),
                ..Default::default()
            },
            size,
        );
        texture.create_view(&Default::default())
    }

    fn group(&self, p: &MeshPart, map: &gpu::TextureView) -> gpu::BindGroup {
        use gpu::{BindGroupEntry as Entry, BindingResource as Resource, BufferUsages as Usage};
        let buffer = |contents: &[u8], usage| {
            self.device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        let vertices = buffer(cast_slice(&p.vertices), Usage::STORAGE);
        let indices = buffer(cast_slice(&p.indices), Usage::STORAGE);
        let material = buffer(
            cast_slice(&[p.material.roughness, p.material.metallic, 0., 0.]),
            Usage::UNIFORM,
        );
        self.device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(1),
            entries: &[
                Entry {
                    binding: 0,
                    resource: vertices.as_entire_binding(),
                },
                Entry {
                    binding: 1,
                    resource: indices.as_entire_binding(),
                },
                Entry {
                    binding: 2,
                    resource: Resource::TextureView(map),
                },
                Entry {
                    binding: 3,
                    resource: Resource::Sampler(&self.sampler),
                },
                Entry {
                    binding: 4,
                    resource: material.as_entire_binding(),
                },
            ],
        })
    }
}
