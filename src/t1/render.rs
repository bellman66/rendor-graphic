use std::sync::Arc;
use wgpu::{Device, Instance, Queue, Surface, SurfaceConfiguration};
use winit::window::Window;

pub struct Gpu {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    config: SurfaceConfiguration,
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

        Self {
            surface,
            device,
            queue,
            config,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self, t: f32) {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        {
            encoder.begin_render_pass(
                &wgpu::RenderPassDescriptor {
                    label: Some("clear pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: (t.sin() * 0.5 + 0.5) as f64 * 0.5,
                                g: 0.1,
                                b: ((t * 0.7).cos() * 0.5 + 0.5) as f64 * 0.6,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                }
            );
        }

        // submit + present
        self.queue.submit([encoder.finish()]);
        frame.present();
    }
}
