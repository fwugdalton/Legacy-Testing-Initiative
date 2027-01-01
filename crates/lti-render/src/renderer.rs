//! Everything that touches the graphics card.

use bytemuck::Pod;
use lti_assets::Image;
use wgpu::util::DeviceExt;

use crate::camera::Camera;
use crate::mesh::{ColorVertex, SurfaceVertex};

/// How many materials the faces of a level use, in this order: floor, ceiling
/// and wall that accept portals, then floor and wall that reject them. The
/// materials of models come after them.
pub const MATERIAL_COUNT: usize = 5;

/// Width and height of every material, in pixels.
const MATERIAL_SIZE: u32 = 512;

/// Samples per pixel, for smooth edges.
const SAMPLES: u32 = 4;

/// Format in which the scene is drawn. The conversion to sRGB is automatic.
const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The same pixels without the conversion, which is what egui expects to read.
const OUTPUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Format of the depth buffer.
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Color behind the level, in linear values: a dark blue gray, or the light gray of the
/// editor of Portal 2.
const BACKGROUNDS: [wgpu::Color; 2] = [
    wgpu::Color {
        r: 0.012,
        g: 0.016,
        b: 0.022,
        a: 1.0,
    },
    wgpu::Color {
        r: 0.597,
        g: 0.610,
        b: 0.591,
        a: 1.0,
    },
];

/// Images the scene is drawn to.
struct Target {
    size: [u32; 2],
    /// Several samples per pixel, before they are combined.
    samples: wgpu::TextureView,
    depth: wgpu::TextureView,
    /// Final image, to draw to.
    resolved: wgpu::TextureView,
}

/// Triangles stored in the graphics card.
struct Mesh {
    buffer: wgpu::Buffer,
    vertices: u32,
}

impl Mesh {
    /// Uploads vertices.
    fn new<T: Pod>(device: &wgpu::Device, vertices: &[T]) -> Self {
        Self {
            buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("lti mesh"),
                contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            vertices: u32::try_from(vertices.len()).unwrap_or(0),
        }
    }

    /// Draws every triangle with the pipeline in use.
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        // Empty buffers cannot be bound.
        if self.vertices > 0 {
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..self.vertices, 0..1);
        }
    }
}

/// Draws levels to an image that the interface can show.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    view_buffer: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    bindings: wgpu::BindGroup,
    surface_pipeline: wgpu::RenderPipeline,
    color_pipeline: wgpu::RenderPipeline,
    surfaces: Mesh,
    target: Option<Target>,
    /// Whether what is behind the level is light.
    pub light: bool,
}

impl Renderer {
    /// Prepares the pipelines. Plain colors stand in for the materials until
    /// [`Renderer::set_materials`] is called.
    #[must_use]
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let layout = binding_layout(device);
        let view_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lti view"),
            size: size_of::<glam::Mat4>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lti pipelines"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let surface_pipeline = pipeline(
            device,
            &pipeline_layout,
            &shader,
            ["surface_vertex", "surface_fragment"],
            wgpu::VertexBufferLayout {
                array_stride: size_of::<SurfaceVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x3, 1 => Float32x2, 2 => Uint32, 3 => Float32
                ],
            },
            false,
        );
        let color_pipeline = pipeline(
            device,
            &pipeline_layout,
            &shader,
            ["color_vertex", "color_fragment"],
            wgpu::VertexBufferLayout {
                array_stride: size_of::<ColorVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
            },
            true,
        );
        // Light gray accepts portals and dark brown rejects them, close to the
        // average colors of the real materials.
        let plain: [_; MATERIAL_COUNT] = [
            [120, 126, 130],
            [120, 126, 130],
            [150, 155, 156],
            [62, 54, 50],
            [48, 42, 40],
        ]
        .map(|[r, g, b]| Image {
            width: 1,
            height: 1,
            rgba: vec![r, g, b, 255],
        });
        let bindings = bind(device, queue, &layout, &view_buffer, &plain);
        Self {
            surfaces: Mesh::new::<SurfaceVertex>(device, &[]),
            device: device.clone(),
            queue: queue.clone(),
            view_buffer,
            layout,
            bindings,
            surface_pipeline,
            color_pipeline,
            target: None,
            light: false,
        }
    }

    /// Replaces the materials. See [`MATERIAL_COUNT`] for the order.
    pub fn set_materials(&mut self, materials: &[Image]) {
        self.bindings = bind(
            &self.device,
            &self.queue,
            &self.layout,
            &self.view_buffer,
            materials,
        );
    }

    /// Replaces the faces of the level.
    pub fn set_surfaces(&mut self, vertices: &[SurfaceVertex]) {
        self.surfaces = Mesh::new(&self.device, vertices);
    }

    /// Changes the size of the image, in pixels.
    ///
    /// Returns the new image if it had to be created again, so the interface
    /// can start showing it.
    pub fn resize(&mut self, size: [u32; 2]) -> Option<wgpu::TextureView> {
        let limit = self.device.limits().max_texture_dimension_2d;
        let size = size.map(|side| side.clamp(1, limit));
        if self.target.as_ref().is_some_and(|t| t.size == size) {
            return None;
        }
        let (target, output) = self.target(size);
        self.target = Some(target);
        Some(output)
    }

    /// Creates the images for a size, and a view of the last one for the interface.
    fn target(&self, size: [u32; 2]) -> (Target, wgpu::TextureView) {
        let texture = |format, sample_count, usage| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("lti target"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[OUTPUT_FORMAT][..usize::from(format == COLOR_FORMAT)],
            })
        };
        let attachment = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let view = wgpu::TextureViewDescriptor::default();
        let resolved = texture(
            COLOR_FORMAT,
            1,
            attachment | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
        );
        let output = resolved.create_view(&wgpu::TextureViewDescriptor {
            format: Some(OUTPUT_FORMAT),
            usage: Some(wgpu::TextureUsages::TEXTURE_BINDING),
            ..Default::default()
        });
        let target = Target {
            size,
            samples: texture(COLOR_FORMAT, SAMPLES, attachment).create_view(&view),
            depth: texture(DEPTH_FORMAT, SAMPLES, attachment).create_view(&view),
            resolved: resolved.create_view(&view),
        };
        (target, output)
    }

    /// Draws something else to an image of its own, with nothing behind it.
    #[must_use]
    pub fn picture(
        &self,
        size: [u32; 2],
        camera: &Camera,
        surfaces: &[SurfaceVertex],
        overlay: &[ColorVertex],
    ) -> wgpu::TextureView {
        let (target, output) = self.target(size);
        let surfaces = Mesh::new(&self.device, surfaces);
        self.paint(
            &target,
            camera,
            &surfaces,
            overlay,
            wgpu::Color::TRANSPARENT,
        );
        output
    }

    /// Draws something else with the usual background, and returns its pixels as RGBA, from
    /// the top left. Returns `None` if the graphics card fails.
    #[must_use]
    pub fn photo(
        &self,
        size: [u32; 2],
        camera: &Camera,
        surfaces: &[SurfaceVertex],
        overlay: &[ColorVertex],
    ) -> Option<Vec<u8>> {
        let (target, output) = self.target(size);
        let surfaces = Mesh::new(&self.device, surfaces);
        self.paint(&target, camera, &surfaces, overlay, BACKGROUNDS[0]);

        let row = 4 * size[0];
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("lti photo"),
            size: u64::from(padded * size[1]),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            output.texture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            output.texture().size(),
        );
        self.queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            // Fails only if this function is not waiting anymore.
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        receiver.recv().ok()?.ok()?;
        let bytes = buffer.get_mapped_range(..).ok()?;
        let rows = bytes.chunks(padded as usize);
        Some(
            rows.flat_map(|line| &line[..row as usize])
                .copied()
                .collect(),
        )
    }

    /// Draws the level and then `overlay` on top of its faces.
    ///
    /// Does nothing before the first call to [`Renderer::resize`].
    pub fn draw(&self, camera: &Camera, overlay: &[ColorVertex]) {
        if let Some(target) = &self.target {
            let background = BACKGROUNDS[usize::from(self.light)];
            self.paint(target, camera, &self.surfaces, overlay, background);
        }
    }

    /// Draws a scene to some images.
    fn paint(
        &self,
        target: &Target,
        camera: &Camera,
        surfaces: &Mesh,
        overlay: &[ColorVertex],
        background: wgpu::Color,
    ) {
        let aspect = target.size[0] as f32 / target.size[1] as f32;
        self.queue.write_buffer(
            &self.view_buffer,
            0,
            bytemuck::bytes_of(&camera.matrix(aspect)),
        );
        let overlay = Mesh::new(&self.device, overlay);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("lti frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lti frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.samples,
                    resolve_target: Some(&target.resolved),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(background),
                        store: wgpu::StoreOp::Discard,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations {
                        // Zero is infinity, see `Camera::matrix`.
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_pipeline(&self.surface_pipeline);
            surfaces.draw(&mut pass);
            pass.set_pipeline(&self.color_pipeline);
            overlay.draw(&mut pass);
        }
        self.queue.submit([encoder.finish()]);
    }
}

/// Describes what the shader reads: camera, materials and sampler.
fn binding_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty,
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("lti bindings"),
        entries: &[
            entry(
                0,
                wgpu::ShaderStages::VERTEX,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            entry(
                1,
                wgpu::ShaderStages::FRAGMENT,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
            ),
            entry(
                2,
                wgpu::ShaderStages::FRAGMENT,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    })
}

/// Uploads the materials and connects them to the shader.
fn bind(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    view_buffer: &wgpu::Buffer,
    materials: &[Image],
) -> wgpu::BindGroup {
    let mip_level_count = MATERIAL_SIZE.ilog2() + 1;
    // Each material is followed by its reduced versions, which avoid flicker
    // when seen from far away.
    let mut data = Vec::new();
    for material in materials {
        let mut size = MATERIAL_SIZE as usize;
        let mut pixels = resample(material, size);
        for _ in 1..mip_level_count {
            data.extend_from_slice(&pixels);
            pixels = halve(&pixels, size);
            size /= 2;
        }
        data.extend_from_slice(&pixels);
    }
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("lti materials"),
            size: wgpu::Extent3d {
                width: MATERIAL_SIZE,
                height: MATERIAL_SIZE,
                depth_or_array_layers: materials.len() as u32,
            },
            mip_level_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        &data,
    );
    let materials = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("lti materials"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 8,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("lti bindings"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: view_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&materials),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

/// Creates a pipeline. The ones for overlays blend with what is behind them and
/// win over the face they cover.
fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    [vertex_entry, fragment_entry]: [&str; 2],
    vertices: wgpu::VertexBufferLayout<'_>,
    overlay: bool,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(vertex_entry),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(vertices)],
        },
        primitive: wgpu::PrimitiveState {
            // Hides walls seen from behind, which opens the view to the inside
            // of the room from any angle.
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(!overlay),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: wgpu::StencilState::default(),
            bias: if overlay {
                // Positive is closer, because the depth is reversed.
                wgpu::DepthBiasState {
                    constant: 16,
                    slope_scale: 1.0,
                    clamp: 0.0,
                }
            } else {
                wgpu::DepthBiasState::default()
            },
        }),
        multisample: wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: COLOR_FORMAT,
                blend: overlay.then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Stretches an image to a square by repeating or skipping pixels. The real
/// materials already have the right size and are only copied.
fn resample(image: &Image, size: usize) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let from = (y * image.height / size * image.width + x * image.width / size) * 4;
            let pixel = image.rgba.get(from..from + 4);
            pixels.extend_from_slice(pixel.unwrap_or(&[255, 0, 255, 255]));
        }
    }
    pixels
}

/// Reduces a square image to half its size, averaging groups of four pixels.
fn halve(pixels: &[u8], size: usize) -> Vec<u8> {
    let half = size / 2;
    let mut reduced = Vec::with_capacity(half * half * 4);
    for y in 0..half {
        for x in 0..half {
            for channel in 0..4 {
                let at =
                    |dx, dy| u16::from(pixels[((y * 2 + dy) * size + x * 2 + dx) * 4 + channel]);
                let sum = at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1);
                reduced.push(u8::try_from(sum / 4).unwrap_or(255));
            }
        }
    }
    reduced
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_are_resized() {
        let image = Image {
            width: 2,
            height: 1,
            rgba: vec![0, 0, 0, 255, 100, 200, 40, 255],
        };
        let pixels = resample(&image, 4);
        assert_eq!(pixels.len(), 4 * 4 * 4);
        assert_eq!(pixels[4..12], [0, 0, 0, 255, 100, 200, 40, 255]);
        let small = halve(&halve(&pixels, 4), 2);
        assert_eq!(small, [50, 100, 20, 255]);
    }
}
