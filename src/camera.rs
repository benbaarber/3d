use glam::*;
use miniquad::*;

pub struct Camera {
    pub pos: Vec3,
    pub ori: Quat,
    pub move_speed: f32,
    pub look_speed: f32,
    pub look_sens: f32,
}

impl Camera {
    pub fn new() -> Camera {
        Camera {
            pos: vec3(0.0, 1.0, 8.0),
            ori: Quat::IDENTITY,
            move_speed: 0.1,
            look_speed: 0.02,
            look_sens: 0.001,
        }
    }

    fn forward(&self) -> Vec3 {
        let mut v = self.ori * Vec3::NEG_Z;
        v.y = 0.0;
        v.normalize()
    }

    fn right(&self) -> Vec3 {
        self.ori * Vec3::X
    }

    fn up(&self) -> Vec3 {
        Vec3::Y
    }

    pub fn kmove(&mut self, key: KeyCode) {
        use KeyCode::*;
        match key {
            W => self.pos += self.forward() * self.move_speed,
            A => self.pos -= self.right() * self.move_speed,
            S => self.pos -= self.forward() * self.move_speed,
            D => self.pos += self.right() * self.move_speed,
            Space => self.pos += self.up() * self.move_speed,
            LeftShift => {
                let pos = self.pos - self.up() * self.move_speed;
                if pos.y >= 0.0 {
                    self.pos = pos;
                }
            }
            I => self.ori *= Quat::from_axis_angle(Vec3::X, self.look_speed),
            J => self.ori *= Quat::from_axis_angle(Vec3::Y, self.look_speed),
            K => self.ori *= Quat::from_axis_angle(Vec3::X, -self.look_speed),
            L => self.ori *= Quat::from_axis_angle(Vec3::Y, -self.look_speed),
            _ => (),
        }
    }

    pub fn mmove(&mut self, d: Vec2) {
        let yaw = Quat::from_axis_angle(Vec3::Y, -d.x * self.look_sens);
        let pitch = Quat::from_axis_angle(Vec3::X, -d.y * self.look_sens);
        self.ori = yaw * self.ori * pitch;
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.ori, self.pos).inverse()
    }
}
