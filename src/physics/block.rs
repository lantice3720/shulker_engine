use crate::physics::{AABB, Direction, Vec3, Vec3f};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Block {
    Solid,
    Slab {
        upper: bool,
    },
    Stair {
        upside_down: bool,
        facing: Direction,
        shape: StairShape,
    },
    Trapdoor {
        open: bool,
        facing: Direction,
        upside_down: bool,
    },
}

impl Block {
    pub fn get_hitboxes(&self) -> Vec<AABB> {
        match self {
            Block::Solid => vec![AABB::new(
                Vec3f::new(0.0, 0.0, 0.0),
                Vec3f::new(1.0, 1.0, 1.0),
            )],
            Block::Slab { upper } => {
                if *upper {
                    vec![AABB::new(
                        Vec3f::new(0.0, 0.5, 0.0),
                        Vec3f::new(1.0, 1.0, 1.0),
                    )]
                } else {
                    vec![AABB::new(
                        Vec3f::new(0.0, 0.0, 0.0),
                        Vec3f::new(1.0, 0.5, 1.0),
                    )]
                }
            }
            Block::Stair {
                upside_down,
                facing,
                shape,
            } => {
                let mut hitboxes = vec![AABB::new(
                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.0),
                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                )];
                match shape {
                    StairShape::Straight => {
                        match facing {
                            Direction::North => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.0),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 0.5),
                                ));
                            }
                            Direction::South => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.5),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                            }
                            Direction::East => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.5, if *upside_down { 0.5 } else { 0.0 }, 0.0),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                            }
                            Direction::West => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.0),
                                    Vec3f::new(0.5, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                            }
                            _ => {}
                        }
                    }
                    StairShape::InnerLeft => {
                        match facing {
                            Direction::North => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.0),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 0.5),
                                ));
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.5),
                                    Vec3f::new(0.5, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                            }
                            Direction::South => {
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.0, if *upside_down { 0.5 } else { 0.0 }, 0.5),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                                hitboxes.push(AABB::new(
                                    Vec3f::new(0.5, if *upside_down { 0.5 } else { 0.0 }, 0.5),
                                    Vec3f::new(1.0, if *upside_down { 1.0 } else { 0.5 }, 1.0),
                                ));
                            }
                            // TODO Implement other directions
                            _ => {}
                        }
                    }
                    _ => {}
                }

                hitboxes
            }
            Block::Trapdoor {
                open,
                facing,
                upside_down,
            } => {
                // TODO Implement trapdoor hitboxes
                let hitbox = AABB::new(
                    Vec3f::new(0.25, if *upside_down { 1.5 } else { 1.25 }, 0.25),
                    Vec3f::new(0.75, if *upside_down { 2.5 } else { 2.25 }, 0.75),
                );
                vec![hitbox]
            }
        }
    }
}

/**
"straight" is the default stairs shape.
"inner" is an "inside corner" stair shape, with two full-block and two stair-shaped side faces.
"outer" is an "outside corner" stair shape, with two stair-shaped and two half-block side faces.
"left" and "right" specify in which direction is the higher part of the step.
*/
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum StairShape {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

// struct BlockProperties {
//     pub slipperiness: f32,
//     pub is_liquid: bool,
// }
