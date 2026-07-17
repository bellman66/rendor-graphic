use std::sync::Arc;
use wgpu::{Device, Instance, Queue, Surface, SurfaceConfiguration, RenderPipeline};
use wgpu::util::{DeviceExt, RenderEncoder};
use winit::window::Window;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

impl Vertex {
    const ATTRIBS: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

const VERTICES: &[Vertex] = &[
    Vertex { position: [ 0.00,  0.60, 0.0], color: [1.0, 0.3, 0.1] },
    Vertex { position: [-0.57,  0.18, 0.0], color: [0.9, 0.8, 0.1] },
    Vertex { position: [-0.35, -0.49, 0.0], color: [0.1, 0.8, 0.4] },
    Vertex { position: [ 0.35, -0.49, 0.0], color: [0.1, 0.4, 0.9] },
    Vertex { position: [ 0.57,  0.18, 0.0], color: [0.7, 0.2, 0.9] },
];

// 오각형 = 삼각형 3개, 정점은 5개 재사용
const INDICES: &[u16] = &[0, 1, 2, 0, 2, 3, 0, 3, 4];

pub struct RenderGpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
    pipeline: RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    index_count: u32,
}

impl RenderGpu {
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

        // 3. shader 끌어옴
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        // 3.1. 외부에서 사용할 파이프라인 기본 세팅 ( empty 파이프라인 )
        let layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("empty layout"),
                bind_group_layouts: &[],
                push_constant_ranges: &[],
            }
        );

        // 3.2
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
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            }
        );

        // GPU 버퍼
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

        Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            vertex_buffer,
            index_buffer,
            index_count: INDICES.len() as u32,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self) {
        // 1. 해당 프레임 조회
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        // 2. View
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());

        // 3. 일종의 녹음기 실행 ( 메모리 명령 버퍼 )
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        // 4. 버퍼에 주문 입력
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
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                }
            );

            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..self.index_count, 0, 0..1);
        }

        // 5. buffer에 세팅된 내용 push
        self.queue.submit([encoder.finish()]);

        // 6. 그리기 종료
        frame.present();
    }
}
