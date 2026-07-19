use std::sync::Arc;
use glam::{Mat4, Vec3};
use wgpu::{Device, Instance, Queue, Surface, SurfaceConfiguration, RenderPipeline};
use wgpu::util::{DeviceExt, RenderEncoder};
use winit::window::Window;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

// ★ 큐브: 면마다 정점 4개 × 6면 = 24 정점, 36 인덱스
const VERTICES: &[Vertex] = &[
    // +Z 앞면
    Vertex { position: [-0.5, -0.5,  0.5], uv: [0.0, 1.0] },
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [1.0, 1.0] },
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [1.0, 0.0] },
    Vertex { position: [-0.5,  0.5,  0.5], uv: [0.0, 0.0] },
    // -Z 뒷면
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    Vertex { position: [-0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    Vertex { position: [-0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [0.0, 0.0] },
    // +X 오른면
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [0.0, 1.0] },
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [0.0, 0.0] },
    // -X 왼면
    Vertex { position: [-0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    Vertex { position: [-0.5, -0.5,  0.5], uv: [1.0, 1.0] },
    Vertex { position: [-0.5,  0.5,  0.5], uv: [1.0, 0.0] },
    Vertex { position: [-0.5,  0.5, -0.5], uv: [0.0, 0.0] },
    // +Y 윗면
    Vertex { position: [-0.5,  0.5,  0.5], uv: [0.0, 1.0] },
    Vertex { position: [ 0.5,  0.5,  0.5], uv: [1.0, 1.0] },
    Vertex { position: [ 0.5,  0.5, -0.5], uv: [1.0, 0.0] },
    Vertex { position: [-0.5,  0.5, -0.5], uv: [0.0, 0.0] },
    // -Y 아랫면
    Vertex { position: [-0.5, -0.5, -0.5], uv: [0.0, 1.0] },
    Vertex { position: [ 0.5, -0.5, -0.5], uv: [1.0, 1.0] },
    Vertex { position: [ 0.5, -0.5,  0.5], uv: [1.0, 0.0] },
    Vertex { position: [-0.5, -0.5,  0.5], uv: [0.0, 0.0] },
];

const INDICES: &[u16] = &[
    0,  1,  2,  0,  2,  3, // +Z
    4,  5,  6,  4,  6,  7, // -Z
    8,  9, 10,  8, 10, 11, // +X
    12, 13, 14, 12, 14, 15, // -X
    16, 17, 18, 16, 18, 19, // +Y
    20, 21, 22, 20, 22, 23, // -Y
];

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct MvpUniform {
    mvp: [[f32; 4]; 4],
}

fn build_mvp(aspect: f32, t: f32) -> MvpUniform {
    let projection = Mat4::perspective_rh(60f32.to_radians(), aspect, 0.1, 100.0);
    let view = Mat4::look_at_rh(Vec3::new(0.0, 1.2, 2.5), Vec3::ZERO, Vec3::Y);
    let model = Mat4::from_rotation_y(t) * Mat4::from_rotation_x(t * 0.7);
    MvpUniform { mvp: (projection * view * model).to_cols_array_2d() }
}

fn make_checker(size:u32, cell: u32) -> Vec<u8> {
    let mut px = Vec::with_capacity((size * size * 4) as usize);

    for y in 0..size {
        for x in 0..size {
            let on = ((x / cell) + (y / cell)) % 2 == 0;
            let (r, g, b) = if on { (235u8, 120u8, 60u8) } else { (30u8, 30u8, 40u8) };
            px.extend_from_slice(&[r, g, b, 255]);
        }
    }
    px
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

fn create_depth(device: &wgpu::Device, w: u32, h: u32) -> wgpu::TextureView {
    let tex = device.create_texture(
        &wgpu::TextureDescriptor {
            label: Some("depth"),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        }
    );
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
    mvp_buffer: wgpu::Buffer,
    mvp_bind_group: wgpu::BindGroup,
    texture_bind_group: wgpu::BindGroup,
    depth_view: wgpu::TextureView,
}

impl Gpu {
    pub fn new(window: Arc<Window>) -> Self {
        // 1. OS 창과 GPU 간의 연결
        // wgpu - 진입점 ( 그래픽 드라이버 서칭 )
        let instance = Instance::default();
        // 1.1. OS - GPU 간의 인터페이스 ( 연결 )
        let surface = instance.create_surface(window.clone()).expect("Can't create window");

        // 2. 실제 CPU 와의 어뎁터
        // 물리 GPU 핸들러
        let adapter = pollster::block_on(
            instance.request_adapter(
                &wgpu::RequestAdapterOptions{
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                }
            )
        ).expect("Can't create adapter");

        println!("GPU : {}", adapter.get_info().name);

        let (device, queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor::default(), None),
        ).expect("Can't create device");

        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface config");
        surface.configure(&device, &config);

        const TEX_SIZE: u32 = 256;
        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("checker"),
                size: wgpu::Extent3d {
                    width: TEX_SIZE, height: TEX_SIZE, depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            }
        );

        let pixels = make_checker(TEX_SIZE, 32);

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All
            },
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * TEX_SIZE),
                rows_per_image: Some(TEX_SIZE),
            },
            wgpu::Extent3d { width: TEX_SIZE, height: TEX_SIZE, depth_or_array_layers: 1 },
        );
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            ..Default::default()
        });

        let bgl = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("mvp bgl"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }]
            }
        );

        let texture_bgl = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("texture bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ]
            }
        );

        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        let layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("mvp + texture layout"),
                bind_group_layouts: &[&bgl, &texture_bgl],
                push_constant_ranges: &[],
            }
        );

        let pipeline = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("트라이앵글"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Vertex::layout()], // 버텍스 버퍼 없음 — T3에서 채운다
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(config.format.into())], // 출력 = 스왑체인 포맷
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState::default(), // TriangleList, cull 없음
                depth_stencil: Some(
                    wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: true,
                        depth_compare: wgpu::CompareFunction::Less,
                        stencil: Default::default(),
                        bias: Default::default(),
                    }
                ),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            }
        );

        let vertex_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("vertex"),
                contents: bytemuck::cast_slice(VERTICES),
                usage: wgpu::BufferUsages::VERTEX
            }
        );

        let index_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("index"),
                contents: bytemuck::cast_slice(INDICES),
                usage: wgpu::BufferUsages::INDEX
            }
        );

        let mvp_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("mvp"),
                contents: bytemuck::bytes_of(&build_mvp(1.0, 0.0)),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            }
        );

        let mvp_bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("mvp"),
                layout: &bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: mvp_buffer.as_entire_binding(),
                }],
            }
        );

        let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("texture bg"),
            layout: &texture_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let depth_view = create_depth(&device, config.width, config.height);

        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            vertex_buffer,
            index_buffer,
            index_count: INDICES.len() as u32,
            mvp_buffer,
            mvp_bind_group,
            texture_bind_group,
            depth_view
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self, t: f32) {
        let aspect = self.config.width as f32 / self.config.height as f32;
        self.queue.write_buffer(
            &self.mvp_buffer,
            0,
            bytemuck::bytes_of(&build_mvp(aspect, t))
        );

        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        {
            let mut pass = encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("clear pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.02, g: 0.04, b: 0.04, a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(
                        wgpu::RenderPassDepthStencilAttachment {
                            view: &self.depth_view,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(1.0),
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }
                    ),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                }
            );

            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.mvp_bind_group, &[]);
            pass.set_bind_group(1, &self.texture_bind_group, &[]);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..self.index_count, 0, 0..1);
        }

        self.queue.submit([encoder.finish()]);
        frame.present();
    }
}
