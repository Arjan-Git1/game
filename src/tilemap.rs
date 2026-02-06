use macroquad::prelude::*;
use noise::{Perlin, NoiseFn, Seedable, Value};

pub enum Tile {
    Grass,
    Water,
    Stone,
    Mountain,
    Sand
}
impl Tile {
    pub fn color(&self)->Color {
        match self {
            Tile::Grass=>GREEN,
            Tile::Water=>BLUE,
            Tile::Stone=>GRAY,
            Tile::Mountain=>GRAY,
            Tile::Sand=>YELLOW
            
        }
    }
    pub fn walkable(&self)-> bool{
        match self{
            Tile::Stone => false,
            Tile::Mountain => false,
            _=>true
        }
    }
}
