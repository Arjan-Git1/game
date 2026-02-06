use crate::tilemap::Tile;
use noise::Perlin;
use noise::NoiseFn;

pub fn map(height: i32, width: i32, scale: f64, perlin: &Perlin) -> Vec<Vec<Tile>> {
    let mut tiles: Vec<Vec<Tile>> = Vec::new();

    for row in 0..height as i32 {
        let mut row_vec = Vec::new();
        for column in 0..width as i32 {
            let xx = scale * row as f64;
            let yy = scale * column as f64;
            let value = perlin.get([xx, yy]);

            let mut tile = Tile::Grass;
            if value < 0.30 {
                tile = Tile::Grass
            } else if value < 0.40 {
                tile = Tile::Grass
            } else if value < 0.45 {
                tile = Tile::Stone
            } else if value < 0.65 {
                tile = Tile::Sand
            } else if value < 0.80 {
                tile = Tile::Mountain
            } else {
                tile = Tile::Water
            }
            let color = tile.color();
            row_vec.push(tile);
        }
        tiles.push(row_vec);
    }

    tiles
}
