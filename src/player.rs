use macroquad::prelude::*;
enum Direction {
    Up,
    Down,
    Right,
    Left,
    Neutral,
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub walk: bool,
}

impl Player {
    pub fn walk(&mut self) {
        let speed = 200.0*get_frame_time();
        let mut direction = Direction::Neutral;
        if is_key_down(KeyCode::Up) {
            direction = Direction::Up;
        } else if is_key_down(KeyCode::Down) {
            direction = Direction::Down;
        } else if is_key_down(KeyCode::Right) {
            direction = Direction::Right;
        } else if is_key_down(KeyCode::Left) {
            direction = Direction::Left;
        }
        match direction {
            Direction::Up => self.y -= speed,
            Direction::Down => self.y += speed,
            Direction::Right => self.x += speed,
            Direction::Left => self.x -= speed,
            Direction::Neutral => self.x += 0.0,
        }
    }
}
