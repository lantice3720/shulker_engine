use crate::physics::Vec3;
use crate::physics::block::Block;
use crate::physics::player::{ModifierOperation, Player};
use crate::physics::{AABB, Vec3f, Vec3i};
use std::collections::HashMap;

pub struct World {
    pub gravity: f32,
    pub players: Vec<Player>,
    pub blocks: HashMap<Vec3i, Block>,
}

impl Default for World {
    fn default() -> Self {
        World {
            gravity: 0.08,
            players: vec![],
            blocks: HashMap::new(),
        }
    }
}

impl World {
    pub fn tick(&mut self) {
        self.players
            .iter_mut()
            .for_each(|player| player.tick(&self.blocks));
    }

    pub fn get_block_hitboxes_in_aabb(blocks: &HashMap<Vec3i, Block>, aabb: &AABB) -> Vec<AABB> {
        let mut hitboxes = Vec::new();
        let min_x = aabb.min.0.floor() as i32;
        let min_y = aabb.min.1.floor() as i32;
        let min_z = aabb.min.2.floor() as i32;
        let max_x = aabb.max.0.ceil() as i32;
        let max_y = aabb.max.1.ceil() as i32;
        let max_z = aabb.max.2.ceil() as i32;

        for x in min_x..max_x {
            for y in min_y..max_y {
                for z in min_z..max_z {
                    let pos = Vec3i::new(x, y, z);
                    if let Some(block) = blocks.get(&pos) {
                        let pos_f = Vec3f::new(x as f32, y as f32, z as f32);
                        for relative_aabb in block.get_hitboxes() {
                            hitboxes.push(AABB::new(
                                relative_aabb.min + pos_f,
                                relative_aabb.max + pos_f,
                            ));
                        }
                    }
                }
            }
        }
        hitboxes
    }
}
