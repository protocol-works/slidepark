//! Windowed first-person play: a winit window, a pointer-locked mouse, and the game stepped at
//! a fixed rate whatever the display's frame rate.

use std::sync::Arc;
use std::time::Instant;

use relic::wgpu;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::game::{Game, Stage};
use crate::input::Input;
use crate::render::FrameRenderer;
use crate::zone::BuildResult;

/// Simulation tick, seconds. Rendering interpolates nothing: at 120 Hz it does not need to.
const TICK: f32 = 1.0 / 120.0;
/// Radians of turn per unit of raw mouse motion.
const MOUSE_SENSITIVITY: f32 = 0.0022;

/// The surface, device and renderer. `surface` is declared first so it drops before `window`.
struct Gpu {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: FrameRenderer,
    window: Arc<Window>,
}

impl Gpu {
    fn new(window: Arc<Window>) -> BuildResult<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("slidepark-device"),
                required_features: wgpu::Features::empty(),
                required_limits:
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            }))?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(wgpu::TextureFormat::is_srgb)
            .or_else(|| caps.formats.first().copied())
            .ok_or("the surface reports no supported format")?;
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: Vec::new(),
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);
        let renderer = FrameRenderer::new(&device);
        Ok(Self {
            surface,
            config,
            device,
            queue,
            renderer,
            window,
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        let max = self.device.limits().max_texture_dimension_2d.max(1);
        let (width, height) = (size.width.clamp(1, max), size.height.clamp(1, max));
        if size.width == 0
            || size.height == 0
            || (width, height) == (self.config.width, self.config.height)
        {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    fn draw(&mut self, game: &mut Game) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            _ => return,
        };
        let size = (self.config.width, self.config.height);
        game.prepare_frame();
        let Some(view) = game.view(size.0 as f32 / size.1 as f32) else {
            return;
        };
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("slidepark-frame"),
            });
        self.renderer.encode(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            size,
            self.config.format,
        );
        let target = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("slidepark-present"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.renderer
                .blit(&self.queue, &mut pass, size, self.config.format);
        }
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}

/// Keys that are held down.
#[derive(Default)]
struct Held {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    sprint: bool,
    /// E or the left mouse button.
    interact: bool,
}

struct App {
    game: Game,
    size: (u32, u32),
    auto_quit: Option<f32>,
    gpu: Option<Gpu>,
    error: Option<String>,
    held: Held,
    /// Edges and mouse motion gathered since the last simulation tick.
    pending: Input,
    grabbed: bool,
    last_frame: Instant,
    accumulator: f32,
    elapsed: f32,
    frames: u32,
    total_frames: u32,
    title_timer: f32,
}

impl App {
    fn set_grab(&mut self, grab: bool) {
        let Some(gpu) = &self.gpu else {
            return;
        };
        if grab {
            let locked = gpu.window.set_cursor_grab(CursorGrabMode::Locked);
            if locked.is_err() {
                let _ = gpu.window.set_cursor_grab(CursorGrabMode::Confined);
            }
        } else {
            let _ = gpu.window.set_cursor_grab(CursorGrabMode::None);
        }
        gpu.window.set_cursor_visible(!grab);
        self.grabbed = grab;
        self.game.set_pointer_captured(grab);
    }

    fn tick_input(&mut self) -> Input {
        let axis = |plus: bool, minus: bool| f32::from(u8::from(plus)) - f32::from(u8::from(minus));
        let input = Input {
            forward: axis(self.held.forward, self.held.back),
            strafe: axis(self.held.right, self.held.left),
            sprint: self.held.sprint,
            interact_held: self.held.interact,
            ..self.pending
        };
        self.pending = Input::default();
        input
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.accumulator += dt;
        self.elapsed += dt;
        while self.accumulator >= TICK {
            let input = self.tick_input();
            self.game.step(TICK, &input);
            self.accumulator -= TICK;
        }
        if let Some(gpu) = &mut self.gpu {
            gpu.draw(&mut self.game);
        }

        self.frames += 1;
        self.total_frames += 1;
        self.title_timer += dt;
        if self.title_timer >= 0.5 {
            let fps = self.frames as f32 / self.title_timer;
            let place = match self.game.stage() {
                Stage::Zone(zone) => self.game.world.zone(zone).map_or("", |z| z.name),
                Stage::Link(link) => self.game.world.link(link).map_or("", |l| l.name),
            };
            let hud = self.game.hud();
            let hint = if self.game.in_title() {
                "press Enter".to_owned()
            } else if !self.grabbed {
                "click to look around".to_owned()
            } else if let Some(prompt) = hud.prompt {
                if prompt.available {
                    format!("E: {} {}", prompt.verb, prompt.object)
                } else {
                    format!("{} {}: {}", prompt.verb, prompt.object, prompt.reason)
                }
            } else {
                hud.objective.to_owned()
            };
            if let Some(gpu) = &self.gpu {
                let stats = gpu.renderer.stats();
                gpu.window.set_title(&format!(
                    "slidepark - {place} - {fps:.0} fps, {} draws - {hint}",
                    stats.draw_calls
                ));
            }
            self.frames = 0;
            self.title_timer = 0.0;
        }
        if self.auto_quit.is_some_and(|limit| self.elapsed >= limit) {
            println!(
                "auto-quit after {:.1} s: {} frames, {:.0} fps average",
                self.elapsed,
                self.total_frames,
                self.total_frames as f32 / self.elapsed.max(1e-3)
            );
            event_loop.exit();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("slidepark")
            .with_inner_size(PhysicalSize::new(self.size.0, self.size.1));
        let gpu = event_loop
            .create_window(attributes)
            .map_err(|e| e.to_string())
            .and_then(|window| Gpu::new(Arc::new(window)).map_err(|e| e.to_string()));
        match gpu {
            Ok(mut gpu) => {
                // Every scene is drawn once before the first frame, so that nothing is
                // uploaded or compiled later, when a ride carries the player into it.
                let started = Instant::now();
                let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
                let mut views = 0;
                self.game.warm(aspect, |view| {
                    gpu.renderer.warm(&gpu.device, &gpu.queue, view);
                    views += 1;
                });
                println!(
                    "warmed the renderer with {views} views in {:.1}s",
                    started.elapsed().as_secs_f32()
                );
                self.gpu = Some(gpu);
                self.last_frame = Instant::now();
            }
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size);
                }
            }
            WindowEvent::Focused(false) => {
                self.set_grab(false);
                self.held = Held::default();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match button {
                    // The first click captures the mouse and leaves the title; after that
                    // the left button interacts like E.
                    MouseButton::Left if down && !self.grabbed => {
                        self.set_grab(true);
                        self.pending.start = true;
                    }
                    MouseButton::Left if down && self.game.in_title() => {
                        self.pending.start = true;
                    }
                    MouseButton::Left => {
                        self.held.interact = down;
                        self.pending.interact |= down;
                    }
                    MouseButton::Right if down && self.grabbed => self.pending.throw = true,
                    _ => {}
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                let pressed = down && !event.repeat;
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                match code {
                    KeyCode::KeyW | KeyCode::ArrowUp => self.held.forward = down,
                    KeyCode::KeyS | KeyCode::ArrowDown => self.held.back = down,
                    KeyCode::KeyA | KeyCode::ArrowLeft => self.held.left = down,
                    KeyCode::KeyD | KeyCode::ArrowRight => self.held.right = down,
                    KeyCode::ShiftLeft | KeyCode::ShiftRight => self.held.sprint = down,
                    KeyCode::Space if pressed => self.pending.jump = true,
                    KeyCode::KeyE => {
                        self.held.interact = down;
                        self.pending.interact |= pressed;
                    }
                    KeyCode::KeyQ if pressed => self.pending.drop = true,
                    KeyCode::Enter | KeyCode::NumpadEnter if pressed => self.pending.start = true,
                    KeyCode::KeyF if pressed => self.pending.flashlight = true,
                    KeyCode::F5 if pressed => self.pending.restart = true,
                    KeyCode::Escape if pressed => self.set_grab(false),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let (true, DeviceEvent::MouseMotion { delta }) = (self.grabbed, event) {
            self.pending.look_yaw -= delta.0 as f32 * MOUSE_SENSITIVITY;
            self.pending.look_pitch -= delta.1 as f32 * MOUSE_SENSITIVITY;
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

/// Opens the window and plays `game` until it is closed, or for `auto_quit` seconds.
pub fn run(game: Game, size: (u32, u32), auto_quit: Option<f32>) -> BuildResult<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        game,
        size,
        auto_quit,
        gpu: None,
        error: None,
        held: Held::default(),
        pending: Input::default(),
        grabbed: false,
        last_frame: Instant::now(),
        accumulator: 0.0,
        elapsed: 0.0,
        frames: 0,
        total_frames: 0,
        title_timer: 0.0,
    };
    event_loop.run_app(&mut app)?;
    match app.error {
        Some(error) => Err(error.into()),
        None => Ok(()),
    }
}
