#![allow(unused)]

mod camera;
mod objects;

use camera::Camera;
use objects::*;

use std::collections::HashSet;

use glam::*;
use miniquad::*;

#[repr(C)]
struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}

impl Vertex {
    const fn attributes() -> [VertexAttribute; 3] {
        [
            VertexAttribute::new("pos", VertexFormat::Float3),
            VertexAttribute::new("normal", VertexFormat::Float3),
            VertexAttribute::new("color", VertexFormat::Float3),
        ]
    }
}

#[repr(C)]
struct Uniforms {
    view: [f32; 16],
    model: [f32; 16],
    proj: [f32; 16],
    light_pos: [f32; 3],
}

impl Uniforms {
    fn layout() -> UniformBlockLayout {
        UniformBlockLayout {
            uniforms: vec![
                UniformDesc::new("view", UniformType::Mat4),
                UniformDesc::new("model", UniformType::Mat4),
                UniformDesc::new("proj", UniformType::Mat4),
                UniformDesc::new("light_pos", UniformType::Float3),
            ],
        }
    }
}

struct Stage {
    ctx: Box<dyn RenderingBackend>,
    pipeline: Pipeline,
    cube_bindings: Bindings,
    floor_bindings: Bindings,

    camera: Camera,
    cube: Cube,
    keys: HashSet<KeyCode>,
    mouse_captured: bool,
    t: u32,
}

impl Stage {
    pub fn new() -> Self {
        let mut ctx = window::new_rendering_backend();

        let cube_bindings = Cube::bindings(&mut ctx);
        let floor_bindings = Floor::bindings(&mut ctx);

        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: include_str!("shaders/obj.vert"),
                    fragment: include_str!("shaders/obj.frag"),
                },
                ShaderMeta {
                    images: vec![],
                    uniforms: Uniforms::layout(),
                },
            )
            .unwrap();

        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &Vertex::attributes(),
            shader,
            PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );

        Self {
            ctx,
            pipeline,
            cube_bindings,
            floor_bindings,
            camera: Camera::new(),
            cube: Cube::new(vec3(0.0, 1.5, 0.0)),
            keys: HashSet::new(),
            mouse_captured: false,
            t: 0,
        }
    }
}

impl EventHandler for Stage {
    fn key_down_event(&mut self, keycode: KeyCode, _keymods: KeyMods, _repeat: bool) {
        self.keys.insert(keycode);
        match keycode {
            KeyCode::Escape => {
                self.mouse_captured = false;
                window::show_mouse(true);
                window::set_cursor_grab(false);
            }
            _ => (),
        }
    }

    fn key_up_event(&mut self, keycode: KeyCode, _keymods: KeyMods) {
        self.keys.remove(&keycode);
    }

    fn raw_mouse_motion(&mut self, dx: f32, dy: f32) {
        if !self.mouse_captured {
            return;
        }
        let d = vec2(dx, dy);
        self.camera.mmove(d);
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.mouse_captured = true;
            window::show_mouse(false);
            window::set_cursor_grab(true);
        }
    }

    fn update(&mut self) {
        // self.cube.ori = self.cube.ori * Quat::from_axis_angle(Vec3::Y, 0.01);
        if self.t % 100 == 0 {
            self.cube.ori = self.cube.ori.normalize();
            self.camera.ori = self.camera.ori.normalize();
        }

        self.t += 1;

        for key in &self.keys {
            self.camera.kmove(*key);
        }
    }

    fn draw(&mut self) {
        let (width, height) = window::screen_size();
        let aspect = width / height;

        let t = self.t as f32 / 100.0;

        let mut uniforms = Uniforms {
            view: self.camera.view_matrix().to_cols_array(),
            model: self.cube.model_matrix().to_cols_array(),
            proj: Mat4::perspective_rh_gl(60f32.to_radians(), aspect, 0.1, 100.0).to_cols_array(),
            light_pos: [t.cos() * 5.0, 5.0, t.sin() * 5.0],
        };

        self.ctx
            .begin_default_pass(PassAction::clear_color(0.1, 0.1, 0.1, 1.0));
        self.ctx.apply_pipeline(&self.pipeline);

        self.ctx.apply_bindings(&self.cube_bindings);
        self.ctx.apply_uniforms(UniformsSource::table(&uniforms));
        self.ctx.draw(0, Cube::INDICES.len() as i32, 1);

        uniforms.model = Floor.model_matrix().to_cols_array();
        self.ctx.apply_bindings(&self.floor_bindings);
        self.ctx.apply_uniforms(UniformsSource::table(&uniforms));
        self.ctx.draw(0, Floor::INDICES.len() as i32, 1);

        self.ctx.end_render_pass();
        self.ctx.commit_frame();
    }
}

fn main() {
    miniquad::start(conf::Conf::default(), || Box::new(Stage::new()));
}
