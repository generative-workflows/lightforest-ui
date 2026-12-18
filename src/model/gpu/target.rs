use super::{COLOR, DEPTH, Model, Renderer, SAMPLES};
use crate::model::ModelView;
use anyhow::{Context, Result};
use bytemuck::cast_slice;
use gpui::RenderImage;
use image::{Frame, RgbaImage};
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};
use wgpu::{self as gpu, TextureUsages as Usage};

/// Reuse the multi-sample attachments and staging buffer between camera edits.
pub struct Target {
    renderer: Renderer,
    uniforms: gpu::Buffer,
    camera: gpu::BindGroup,
    color: gpu::TextureView,
    depth: gpu::TextureView,
    resolved: gpu::Texture,
    readback: gpu::Buffer,
    stride: u32,
    size: [u32; 2],
}

impl Target {
    pub fn matches(&self, model: &Model, size: [u32; 2]) -> bool {
        self.size == size && Arc::ptr_eq(&self.renderer.0, &model.0.renderer.0)
    }

    pub fn new(model: &Model, [width, height]: [u32; 2]) -> Self {
        let renderer = model.0.renderer.clone();
        let device = &renderer.0.device;
        let stride = (width * 4).next_multiple_of(gpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let uniforms = device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: 144,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let camera = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &renderer.0.pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let texture = |format, sample_count, usage| {
            device.create_texture(&gpu::TextureDescriptor {
                label: None,
                size: gpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                sample_count,
                mip_level_count: 1,
                dimension: gpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let color =
            texture(COLOR, SAMPLES, Usage::RENDER_ATTACHMENT).create_view(&Default::default());
        let depth =
            texture(DEPTH, SAMPLES, Usage::RENDER_ATTACHMENT).create_view(&Default::default());
        let resolved = texture(COLOR, 1, Usage::RENDER_ATTACHMENT | Usage::COPY_SRC);
        let readback = device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: u64::from(stride) * u64::from(height),
            usage: gpu::BufferUsages::MAP_READ | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            renderer,
            uniforms,
            camera,
            color,
            depth,
            resolved,
            readback,
            stride,
            size: [width, height],
        }
    }

    pub fn draw(&self, model: &Model, view: ModelView, scale: f32) -> Result<Arc<RenderImage>> {
        let engine = &self.renderer.0;
        let [width, height] = self.size;
        let [eye, projection] = view.camera.matrices(width as f32 / height as f32);
        let mut data = [0f32; 36];
        data[..16].copy_from_slice(&eye.to_cols_array());
        data[16..32].copy_from_slice(&projection.to_cols_array());
        data[32..].copy_from_slice(&[f32::from(view.wireframe), scale, 0.09, 0.19]);
        engine
            .queue
            .write_buffer(&self.uniforms, 0, cast_slice(&data));
        let mut encoder = engine.device.create_command_encoder(&Default::default());
        let resolve = self.resolved.create_view(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: &self.color,
                    depth_slice: None,
                    resolve_target: Some(&resolve),
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::BLACK),
                        store: gpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(gpu::Operations {
                        load: gpu::LoadOp::Clear(1.),
                        store: gpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&engine.pipeline);
            pass.set_bind_group(0, &self.camera, &[]);
            for (i, (part, count)) in model.0.parts.iter().enumerate() {
                pass.set_bind_group(1, part, &[]);
                if i == 0 {
                    pass.draw(0..3, 0..1)
                }
                pass.draw(0..*count, 1..2);
            }
        }
        encoder.copy_texture_to_buffer(
            self.resolved.as_image_copy(),
            gpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: gpu::TexelCopyBufferLayout {
                    bytes_per_row: Some(self.stride),
                    ..Default::default()
                },
            },
            self.resolved.size(),
        );
        let submission = engine.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        self.readback
            .map_async(gpu::MapMode::Read, .., move |outcome| {
                let _ = tx.send(outcome);
            });
        engine.device.poll(gpu::PollType::Wait {
            submission_index: submission,
            timeout: Some(Duration::from_secs(10)),
        })?;
        rx.recv_timeout(Duration::from_secs(1))??;
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        {
            let bytes = self.readback.get_mapped_range(..)?;
            for row in bytes.chunks_exact(self.stride as usize) {
                pixels.extend_from_slice(&row[..width as usize * 4]);
            }
        }
        self.readback.unmap();
        let image = RgbaImage::from_raw(width, height, pixels).context("Incomplete frame")?;
        Ok(Arc::new(RenderImage::new(vec![Frame::new(image)])))
    }
}
