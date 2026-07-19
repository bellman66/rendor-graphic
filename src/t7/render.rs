use std::sync::Arc;
use glam::{Mat4, Vec3};
use wgpu::{Device, Instance, Queue, Surface, SurfaceConfiguration, RenderPipeline};
use wgpu::util::{DeviceExt, RenderEncoder};
use winit::window::Window;

const PYRAMID_OBJ: &str = "\
v 0.0 1.0 0.0
v -1.0 0.0 -1.0
v 1.0 0.0 -1.0
v 1.0 0.0 1.0
v -1.0 0.0 1.0
vt 0.5 0.0
vt 0.0 1.0
vt 1.0 1.0
vn 0.0 0.4472 0.8944
vn 0.8944 0.4472 0.0
vn 0.0 0.4472 -0.8944
vn -0.8944 0.4472 0.0
vn 0.0 -1.0 0.0
f 1/1/1 5/2/1 4/3/1
f 1/1/2 4/2/2 3/3/2
f 1/1/3 3/2/3 2/3/3
f 1/1/4 2/2/4 5/3/4
f 2/2/5 3/3/5 4/1/5
f 2/2/5 4/1/5 5/3/5
";

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
    normal: [f32; 3],
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

struct Mesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

impl Mesh {
    fn from_obj(device: &wgpu::Device, obj_text: &str) -> Self {
        let (models, _materials) = tobj::load_obj_buf(
            &mut std::io::BufReader::new(obj_text.as_bytes()),
            &tobj::LoadOptions { triangulate: true, single_index: true, ..Default::default() },
            |_| Ok(Default::default()), // mtl 파일 없음
        ).expect("obj parse");

        let mesh = &models[0].mesh;

        let vertices: Vec<Vertex> = (0..mesh.positions.len() / 3)
            .map(|i|
                Vertex {
                    position: [
                        mesh.positions[3 * i],
                        mesh.positions[3 * i + 1],
                        mesh.positions[3 * i + 2],
                    ],
                    uv: if mesh.texcoords.is_empty() {
                        [0.0, 0.0]
                    } else {
                        // OBJ의 v좌표는 아래에서 위 — 텍스처 좌표계와 반대라 뒤집는다
                        [mesh.texcoords[2 * i], 1.0 - mesh.texcoords[2 * i + 1]]
                    },
                    normal: if mesh.normals.is_empty() {
                        [0.0, 1.0, 0.0]
                    } else {
                        [mesh.normals[3 * i], mesh.normals[3 * i + 1], mesh.normals[3 * i + 2]]
                    },
                }
            ).collect();

        let vertex_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("mesh vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }
        );

        let index_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("mesh indices"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            }
        );

        Self { vertex_buffer, index_buffer, index_count: mesh.indices.len() as u32 }
    }
}

// - Scene: "Mesh를 어떤 트랜스폼으로"
struct SceneObject {
    model_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    base: Mat4,
    spin: f32
}

impl SceneObject {
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, base: Mat4, spin: f32) -> Self {
        let model_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("model uniform"),
                contents: bytemuck::bytes_of(&base.to_cols_array_2d()),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            }
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("model bg"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });
        Self { model_buffer, bind_group, base, spin }
    }

    fn update(&self, queue: &wgpu::Queue, t: f32) {
        let model = self.base * Mat4::from_rotation_y(t * self.spin);
        queue.write_buffer(&self.model_buffer, 0, bytemuck::bytes_of(&model.to_cols_array_2d()));
    }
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

fn build_view_proj(aspect: f32) -> [[f32; 4]; 4] {
    let projection = Mat4::perspective_rh(60f32.to_radians(), aspect, 0.1, 100.0);
    let view_m = Mat4::look_at_rh(Vec3::new(0.0, 3.5, 6.0), Vec3::ZERO, Vec3::Y);
    (projection * view_m).to_cols_array_2d()
}

pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    depth_view: wgpu::TextureView,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    mesh: Mesh,
    objects: Vec<SceneObject>,
}

impl Gpu {
    pub fn new(window: Arc<Window>) -> Self {
        let instance = Instance::default();
        let surface = instance.create_surface(window.clone()).expect("Can't create window");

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

        let camera_buffer = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("camera uniform"),
                size: 64, // mat4x4<f32>
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }
        );

        let camera_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera bg"),
            layout: &camera_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        let model_bgl = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("model bgl"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            }
        );

        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        let layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("mvp + texture layout"),
                bind_group_layouts: &[&camera_bgl, &model_bgl],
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

        let mesh = Mesh::from_obj(&device, PYRAMID_OBJ);

        let objects : Vec<SceneObject> = (0..5)
            .map(|i| {
                let angle = i as f32 / 5.0 * std::f32::consts::TAU;
                let base = Mat4::from_translation(
                    Vec3::new(
                        angle.cos() * 2.5, 0.0, angle.sin() * 2.5,
                    )
                );

                SceneObject::new(&device, &model_bgl, base, 0.5 + i as f32 * 0.35)
            })
            .collect();

        let depth_view = create_depth(&device, config.width, config.height);

        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            depth_view,
            camera_buffer,
            camera_bind_group,
            mesh,
            objects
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
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&build_view_proj(aspect))
        );

        // 물체별 model 행렬 갱신 — spin 속도만큼 각자 회전
        for obj in &self.objects {
            obj.update(&self.queue, t);
        }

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
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_vertex_buffer(0, self.mesh.vertex_buffer.slice(..));
            pass.set_index_buffer(self.mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

            // draw : 같은 Mesh , 다른 Object를 그림
            for obj in &self.objects {
                pass.set_bind_group(1, &obj.bind_group, &[]);
                pass.draw_indexed(0..self.mesh.index_count, 0, 0..1);
            }
        }

        self.queue.submit([encoder.finish()]);
        frame.present();
    }
}
