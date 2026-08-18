use crate::tilemap::{MAP_HEIGHT, MAP_WIDTH, SAMPLE_MAP, TILE_SIZE};

#[derive(Debug, Clone, Copy)]
pub struct AABB {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl AABB {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
    //Check if two bounding boxes overlap
    pub fn intersects(&self, other: &AABB) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}
///Check if a given bounding box hits any solid wall tile (tile_ty == 1)
pub fn check_wall_collision(box_to_check: AABB) -> bool {
    let map_origin_x = -((MAP_WIDTH as f32 * TILE_SIZE) / 2.0);
    let map_origin_y = -((MAP_HEIGHT as f32 * TILE_SIZE) / 2.0);

    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            if SAMPLE_MAP[y][x] == 1 {
                //Calculate world position for this solid wall tile
                let tile_x = map_origin_x + (x as f32 * TILE_SIZE);
                let tile_y = map_origin_y + (y as f32 * TILE_SIZE);

                let wall_box = AABB::new(tile_x, tile_y, TILE_SIZE, TILE_SIZE);

                if box_to_check.intersects(&wall_box) {
                    return true; // Collision detected!
                }
            }
        }
    }
    false
}
