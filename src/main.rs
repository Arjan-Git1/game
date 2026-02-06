use macroquad::{miniquad::BlendValue, prelude::*};
use noise::{NoiseFn, Perlin, Seedable, Value};
mod map;
mod player;
mod tilemap;
use crate::{map::map, player::Player};
use tilemap::Tile;

#[macroquad::main("Random Terrain Generator")]
async fn main() {
    const tile_size: f32 = 16.0;
    let perlin = Perlin::new(23420);
    let width = (screen_width()*2.0 / tile_size).ceil() as i32;
    let height = (screen_height()*2.0/ tile_size).ceil() as i32;
    let scale = 0.1;
    let mut character = Player {
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
        size: 16.0,
        walk: false,
    };
    let map: Vec<Vec<Tile>> = map(height as i32, width as i32, scale, &perlin);

    loop {
        clear_background(WHITE);
        let camera = Camera2D {
            target: vec2(character.x, character.y),
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),
            ..Default::default()
        };
        set_camera(&camera);
        for (y, row) in map.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let px = x as f32 * tile_size;
                let py = y as f32 * tile_size;

                draw_rectangle(px, py, tile_size, tile_size, tile.color());
            }
        }

        draw_circle(character.x, character.y, character.size, RED);
        character.walk();

        next_frame().await;
    }
}
