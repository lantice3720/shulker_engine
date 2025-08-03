use std::collections::HashMap;
use crate::physics::{Axis, Vec3, Vec3f, Vec3i, AABB};
use crate::physics::block::Block;
use crate::physics::world::World;

pub struct Player {
    pub position: Vec3f,
    pub velocity: Vec3f,
    pub acceleration: Vec3f,
    /// yRot in radians
    pub yaw: f32,
    /// xRot in radians
    pub pitch: f32,
    pub crouching: bool,
    pub sprinting: bool,
    pub on_ground: bool,
    pub effects: Vec<Effect>,
    pub input: Input,
    pub attributes: PlayerAttributes,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            position: Vec3f(0.0, 0.0, 0.0),
            velocity: Vec3f(0.0, 0.0, 0.0),
            acceleration: Vec3f(0.0, 0.0, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            crouching: false,
            sprinting: false,
            on_ground: true,
            effects: vec![],
            input: Input {
                forward: false,
                backward: false,
                left: false,
                right: false,
                jump: false,
                shift: false,
                sprint: false,
                forward_impulse: 0.0,
                left_impulse: 0.0,
            },
            attributes: PlayerAttributes::default(),
        }
    }
}

impl Player {
    pub fn get_aabb(&self) -> AABB {
        let height = if self.crouching { 1.5 } else { 1.8 };
        let width = 0.6;
        AABB::new(
            self.position + Vec3f(self.position.0 - width / 2.0, self.position.1, self.position.2 - width / 2.0),
            self.position + Vec3f(self.position.0 + width / 2.0, self.position.1 + height, self.position.2 + width / 2.0),
        )
    }
    
    pub fn tick(&mut self, blocks: &HashMap<Vec3i, Block>) {
        // TODO baseTick
        // LocalPlayer#aiStep
        // TODO update crouching according to surroundings
        self.crouching = self.input.shift;
        self.input.tick();
        if self.crouching {
            self.input.forward_impulse *= 0.2;
        }
        if self.input.forward_impulse >= 0.8 && !self.crouching {
            // TODO underwater
            self.attributes.movement_speed.add_modifier(
                "sprint",
                0.3,
                ModifierOperation::MultiplyTotal,
            );
        } else {
            self
                .attributes
                .movement_speed
                .remove_modifier("sprint", ModifierOperation::MultiplyTotal);
        }
        // TODO water sinking
        // LivingEntity#aiStep
        if self.velocity.0 < 0.003 {
            self.velocity.0 = 0.;
        }
        if self.velocity.1 < 0.003 {
            self.velocity.1 = 0.;
        }
        if self.velocity.2 < 0.003 {
            self.velocity.2 = 0.;
        }
        self.acceleration.0 = self.input.left_impulse;
        self.acceleration.2 = self.input.forward_impulse;
        // TODO jump inside liquid
        if self.input.jump && self.on_ground {
            let jump_power = self.attributes.jump_height.get_value(); // TODO jump boost effect and block jump factor
            if jump_power > 1e-5 {
                self.velocity.1 = jump_power.max(self.velocity.1);

                if self.sprinting {
                    self.velocity.0 -= self.yaw.sin() * 0.2;
                    self.velocity.2 += self.yaw.cos() * 0.2;
                }
            }
        }

        self.acceleration.0 *= 0.98;
        self.acceleration.2 *= 0.98;

        // travel TODO travel in liquid
        // travelInAir
        // handleRelativeFrictionAndCalculateMovement
        let friction = if self.on_ground { 0.6 } else { 1. }; // TODO get real friction from block
        let friction_speed = if self.on_ground {
            self.attributes.movement_speed.get_value() * 0.21600002
                / (friction * friction * friction)
        } else {
            0.02
        };
        let acceleration_length_squared = self.acceleration.length_squared();
        let input_vector = if acceleration_length_squared < 1e-7 {
            Vec3f(0.0, 0.0, 0.0)
        } else {
            let acceleration_scaled = if acceleration_length_squared > 1.0 {
                self.acceleration.normalize()
            } else {
                self.acceleration
            }.multiply(friction_speed);
            Vec3f(
                acceleration_scaled.0 * self.yaw.cos() - acceleration_scaled.2 * self.yaw.sin(),
                acceleration_scaled.1,
                acceleration_scaled.0 * self.yaw.sin() + acceleration_scaled.2 * self.yaw.cos(),
            )
        };
        self.velocity = self.velocity.add(&input_vector);
        // TODO handleOnClimbable
        // move
        let mut velocity = self.velocity;
        // TODO stuckSpeedMultiplier
        // TODO maybeBackOffFromEdge
        // collide
        // TODO collideWithEntities
        // collide with blocks
        let aabb_expanded = self.get_aabb().expand_by(velocity);
        for block_hitbox in World::get_block_hitboxes_in_aabb(blocks, &aabb_expanded) {
            if block_hitbox.intersects(&self.get_aabb()) {
            }
        }

        let collide_velocity = Vec3f(
            velocity.0 * 0.98,
            velocity.1,
            velocity.2 * 0.98,
        );
    }
}

pub enum Effect {
    Speed(i8),
    Slow(i8),
    Jump(i8),
}

pub struct Input {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub shift: bool,
    pub sprint: bool,
    pub forward_impulse: f32,
    pub left_impulse: f32,
}

impl Input {
    pub fn tick(&mut self) {
        self.forward_impulse = if self.forward == self.backward {
            0.
        } else {
            if self.forward { 1. } else { -1. }
        };
        self.left_impulse = if self.left == self.right {
            0.
        } else {
            if self.left { 1. } else { -1. }
        };
    }
}

pub struct PlayerAttributes {
    pub movement_speed: Attribute,
    pub jump_height: Attribute,
}

impl Default for PlayerAttributes {
    fn default() -> Self {
        PlayerAttributes {
            movement_speed: Attribute {
                base: 0.1,
                modifiers_by_operation: HashMap::new(),
            },
            jump_height: Attribute {
                base: 0.41999998688697815,
                modifiers_by_operation: HashMap::new(),
            },
        }
    }
}

pub struct Attribute {
    base: f32,
    modifiers_by_operation: HashMap<ModifierOperation, HashMap<String, f32>>,
}

impl Attribute {
    pub fn get_value(&self) -> f32 {
        let mut base = self.base;
        for add_modifiers in self.modifiers_by_operation.get(&ModifierOperation::Add) {
            for value in add_modifiers.values() {
                base += value;
            }
        }

        let mut result = base;

        for multiply_base_modifiers in self.modifiers_by_operation.get(&ModifierOperation::MultiplyBase) {
            for value in multiply_base_modifiers.values() {
                result += base * value;
            }
        }

        for multiply_total_modifiers in self.modifiers_by_operation.get(&ModifierOperation::MultiplyTotal) {
            for value in multiply_total_modifiers.values() {
                result *= 1.0 + value;
            }
        }

        result
    }
    
    pub fn add_modifier(&mut self, id: &str, value: f32, operation: ModifierOperation) {
        let modifiers = self.modifiers_by_operation
            .entry(operation)
            .or_insert_with(HashMap::new);
        modifiers.insert(id.parse().unwrap(), value);
    }
    
    pub fn remove_modifier(&mut self, id: &str, operation: ModifierOperation) {
        if let Some(modifiers) = self.modifiers_by_operation.get_mut(&operation) {
            modifiers.remove(id);
        }
    }
}

#[derive(Eq, Hash, PartialEq)]
pub enum ModifierOperation {
    Add,
    MultiplyBase,
    MultiplyTotal,
}
