use super::Vertex;
use glam::*;
use miniquad::*;

pub struct Cube {
    pub pos: Vec3,
    pub ori: Quat,
}

impl Cube {
    pub fn new(pos: Vec3) -> Cube {
        Cube {
            pos,
            ori: Quat::IDENTITY,
        }
    }

    pub fn model_matrix(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.ori, self.pos)
    }
}

pub struct Floor;

impl Floor {
    pub fn model_matrix(&self) -> Mat4 {
        Mat4::IDENTITY
    }
}

// --- vertices and indices ---

impl Cube {
    pub fn bindings(ctx: &mut Box<dyn RenderingBackend>) -> Bindings {
        let cube_vertex_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&Cube::VERTICES),
        );

        let cube_index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&Cube::INDICES),
        );

        let cube_bindings = Bindings {
            vertex_buffers: vec![cube_vertex_buffer],
            index_buffer: cube_index_buffer,
            images: vec![],
        };

        cube_bindings
    }

    // 24 vertices (4 per face, 6 faces)
    pub const VERTICES: [Vertex; 24] = [
        // Back face (normal pointing -Z)
        Vertex {
            pos: [-1.0, -1.0, -1.0],
            normal: [0.0, 0.0, -1.0],
            color: [1.0, 0.0, 0.0],
        },
        Vertex {
            pos: [1.0, -1.0, -1.0],
            normal: [0.0, 0.0, -1.0],
            color: [1.0, 0.0, 0.0],
        },
        Vertex {
            pos: [1.0, 1.0, -1.0],
            normal: [0.0, 0.0, -1.0],
            color: [1.0, 0.0, 0.0],
        },
        Vertex {
            pos: [-1.0, 1.0, -1.0],
            normal: [0.0, 0.0, -1.0],
            color: [1.0, 0.0, 0.0],
        },
        // Front face (normal pointing +Z)
        Vertex {
            pos: [-1.0, -1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
            color: [0.0, 1.0, 0.0],
        },
        Vertex {
            pos: [1.0, -1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
            color: [0.0, 1.0, 0.0],
        },
        Vertex {
            pos: [1.0, 1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
            color: [0.0, 1.0, 0.0],
        },
        Vertex {
            pos: [-1.0, 1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
            color: [0.0, 1.0, 0.0],
        },
        // Left face (normal pointing -X)
        Vertex {
            pos: [-1.0, -1.0, -1.0],
            normal: [-1.0, 0.0, 0.0],
            color: [0.0, 0.0, 1.0],
        },
        Vertex {
            pos: [-1.0, 1.0, -1.0],
            normal: [-1.0, 0.0, 0.0],
            color: [0.0, 0.0, 1.0],
        },
        Vertex {
            pos: [-1.0, 1.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
            color: [0.0, 0.0, 1.0],
        },
        Vertex {
            pos: [-1.0, -1.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
            color: [0.0, 0.0, 1.0],
        },
        // Right face (normal pointing +X)
        Vertex {
            pos: [1.0, -1.0, -1.0],
            normal: [1.0, 0.0, 0.0],
            color: [1.0, 1.0, 0.0],
        },
        Vertex {
            pos: [1.0, -1.0, 1.0],
            normal: [1.0, 0.0, 0.0],
            color: [1.0, 1.0, 0.0],
        },
        Vertex {
            pos: [1.0, 1.0, 1.0],
            normal: [1.0, 0.0, 0.0],
            color: [1.0, 1.0, 0.0],
        },
        Vertex {
            pos: [1.0, 1.0, -1.0],
            normal: [1.0, 0.0, 0.0],
            color: [1.0, 1.0, 0.0],
        },
        // Bottom face (normal pointing -Y)
        Vertex {
            pos: [-1.0, -1.0, -1.0],
            normal: [0.0, -1.0, 0.0],
            color: [1.0, 0.0, 1.0],
        },
        Vertex {
            pos: [-1.0, -1.0, 1.0],
            normal: [0.0, -1.0, 0.0],
            color: [1.0, 0.0, 1.0],
        },
        Vertex {
            pos: [1.0, -1.0, 1.0],
            normal: [0.0, -1.0, 0.0],
            color: [1.0, 0.0, 1.0],
        },
        Vertex {
            pos: [1.0, -1.0, -1.0],
            normal: [0.0, -1.0, 0.0],
            color: [1.0, 0.0, 1.0],
        },
        // Top face (normal pointing +Y)
        Vertex {
            pos: [-1.0, 1.0, -1.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.0, 1.0, 1.0],
        },
        Vertex {
            pos: [1.0, 1.0, -1.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.0, 1.0, 1.0],
        },
        Vertex {
            pos: [1.0, 1.0, 1.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.0, 1.0, 1.0],
        },
        Vertex {
            pos: [-1.0, 1.0, 1.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.0, 1.0, 1.0],
        },
    ];

    #[rustfmt::skip]
    pub const INDICES: [u16; 36] = [
        // Back face (red)
        0, 1, 2,  0, 2, 3,
        // Front face (green)
        4, 5, 6,  4, 6, 7,
        // Left face (blue)
        8, 9, 10,  8, 10, 11,
        // Right face (yellow)
        12, 13, 14,  12, 14, 15,
        // Bottom face (magenta)
        16, 17, 18,  16, 18, 19,
        // Top face (cyan)
        20, 21, 22,  20, 22, 23,
    ];
}

impl Floor {
    pub fn bindings(ctx: &mut Box<dyn RenderingBackend>) -> Bindings {
        let floor_vertex_buffer = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&Floor::VERTICES),
        );

        let floor_index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&Floor::INDICES),
        );

        let floor_bindings = Bindings {
            vertex_buffers: vec![floor_vertex_buffer],
            index_buffer: floor_index_buffer,
            images: vec![],
        };

        floor_bindings
    }

    pub const VERTICES: [Vertex; 4] = [
        Vertex {
            pos: [-10.0, 0.0, -10.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.3, 0.3, 0.3],
        },
        Vertex {
            pos: [10.0, 0.0, -10.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.3, 0.3, 0.3],
        },
        Vertex {
            pos: [10.0, 0.0, 10.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.3, 0.3, 0.3],
        },
        Vertex {
            pos: [-10.0, 0.0, 10.0],
            normal: [0.0, 1.0, 0.0],
            color: [0.3, 0.3, 0.3],
        },
    ];

    // Two triangles
    pub const INDICES: [u16; 6] = [0, 1, 2, 0, 2, 3];
}
