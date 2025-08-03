mod block;
mod player;
pub mod world;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Direction {
    /// negative Z
    North,
    /// positive Z
    South,
    /// positive X
    East,
    /// negative X
    West,
    /// positive Y
    Up,
    /// negative Y
    Down,
}

impl Direction {
    pub fn to_axis(&self) -> Axis {
        match self {
            Direction::North | Direction::South => Axis::Z,
            Direction::East | Direction::West => Axis::X,
            Direction::Up | Direction::Down => Axis::Y,
        }
    }

    pub fn opposite(&self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }
}

pub trait Vec3 {
    type Scalar: Copy
        + Default
        + PartialOrd
        + std::ops::Add<Output = Self::Scalar>
        + std::ops::Sub<Output = Self::Scalar>
        + std::ops::Mul<Output = Self::Scalar>
        + std::ops::Div<Output = Self::Scalar>
        + std::fmt::Debug;

    fn new(x: Self::Scalar, y: Self::Scalar, z: Self::Scalar) -> Self;
    fn x(&self) -> Self::Scalar;
    fn y(&self) -> Self::Scalar;
    fn z(&self) -> Self::Scalar;

    fn length_squared(&self) -> Self::Scalar {
        self.x() * self.x() + self.y() * self.y() + self.z() * self.z()
    }

    fn length(&self) -> Self::Scalar;

    fn normalize(&self) -> Self
    where
        Self: Sized,
    {
        let len = self.length();
        if len == Self::Scalar::default() {
            Self::new(
                Self::Scalar::default(),
                Self::Scalar::default(),
                Self::Scalar::default(),
            )
        } else {
            Self::new(self.x() / len, self.y() / len, self.z() / len)
        }
    }
    fn multiply(&self, scalar: Self::Scalar) -> Self;
    fn add(&self, other: &Self) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec3i(pub i32, pub i32, pub i32);

impl Vec3 for Vec3i {
    type Scalar = i32;

    fn new(x: Self::Scalar, y: Self::Scalar, z: Self::Scalar) -> Self {
        Vec3i(x, y, z)
    }

    fn x(&self) -> Self::Scalar {
        self.0
    }

    fn y(&self) -> Self::Scalar {
        self.1
    }

    fn z(&self) -> Self::Scalar {
        self.2
    }

    fn length(&self) -> Self::Scalar {
        (self.length_squared() as f64).sqrt() as i32
    }

    fn multiply(&self, scalar: Self::Scalar) -> Self {
        Vec3i(self.0 * scalar, self.1 * scalar, self.2 * scalar)
    }

    fn add(&self, other: &Self) -> Self {
        Vec3i(self.0 + other.0, self.1 + other.1, self.2 + other.2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3f(pub f32, pub f32, pub f32);

impl Vec3 for Vec3f {
    type Scalar = f32;

    fn new(x: Self::Scalar, y: Self::Scalar, z: Self::Scalar) -> Self {
        Vec3f(x, y, z)
    }

    fn x(&self) -> Self::Scalar {
        self.0
    }

    fn y(&self) -> Self::Scalar {
        self.1
    }

    fn z(&self) -> Self::Scalar {
        self.2
    }

    fn length(&self) -> Self::Scalar {
        (self.length_squared() as f64).sqrt() as f32
    }

    fn multiply(&self, scalar: Self::Scalar) -> Self {
        Vec3f(self.0 * scalar, self.1 * scalar, self.2 * scalar)
    }

    fn add(&self, other: &Self) -> Self {
        Vec3f(self.0 + other.0, self.1 + other.1, self.2 + other.2)
    }
}

macro_rules! impl_vec3_ops {
    ($Vec3Type:ty) => {
        impl std::ops::Add for $Vec3Type {
            type Output = Self;
            fn add(self, rhs: Self) -> Self::Output {
                Self::new(self.x() + rhs.x(), self.y() + rhs.y(), self.z() + rhs.z())
            }
        }
        impl std::ops::Sub for $Vec3Type {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self::Output {
                Self::new(self.x() - rhs.x(), self.y() - rhs.y(), self.z() - rhs.z())
            }
        }
    };
}

impl_vec3_ops!(Vec3f);
impl_vec3_ops!(Vec3i);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AABB {
    pub min: Vec3f,
    pub max: Vec3f,
}

impl AABB {
    pub fn new(min: Vec3f, max: Vec3f) -> Self {
        AABB { min, max }
    }

    pub fn contains(&self, point: &Vec3f) -> bool {
        point.0 >= self.min.0 && point.0 <= self.max.0
            && point.1 >= self.min.1 && point.1 <= self.max.1
            && point.2 >= self.min.2 && point.2 <= self.max.2
    }

    pub fn intersects(&self, other: &AABB) -> bool {
        self.min.0 <= other.max.0 && self.max.0 >= other.min.0
            && self.min.1 <= other.max.1 && self.max.1 >= other.min.1
            && self.min.2 <= other.max.2 && self.max.2 >= other.min.2
    }

    pub fn move_by(&self, amount: Vec3f) -> Self {
        AABB {
            min: Vec3f(
                self.min.0 + amount.0,
                self.min.1 + amount.1,
                self.min.2 + amount.2,
            ),
            max: Vec3f(
                self.max.0 + amount.0,
                self.max.1 + amount.1,
                self.max.2 + amount.2,
            ),
        }
    }

    /**
     * axis에 따라 intended_distance만큼 이동할 때, 충돌이 일어나지 않는 최대 거리를 반환합니다.
     */
    pub fn movable_distance_with_collision(
        &self,
        other: &AABB,
        axis: Axis,
        intended_distance: f32,
    ) -> f32 {
        let (s_min, s_max) = match axis {
            Axis::X => (self.min.0, self.max.0),
            Axis::Y => (self.min.1, self.max.1),
            Axis::Z => (self.min.2, self.max.2),
        };
        let (o_min, o_max) = match axis {
            Axis::X => (other.min.0, other.max.0),
            Axis::Y => (other.min.1, other.max.1),
            Axis::Z => (other.min.2, other.max.2),
        };

        if intended_distance == 0.0 {
            return 0.0;
        }

        if intended_distance > 0.0 {
            if s_min >= o_max {
                return intended_distance;
            }

            let gap = o_min - s_max;
            let effective_gap = gap.max(0.0);
            intended_distance.min(effective_gap)
        } else {
            if s_max <= o_min {
                return intended_distance;
            }

            let gap = s_min - o_max;
            let effective_gap_magnitude = gap.max(0.0);
            // `intended_distance`는 음수. `-effective_gap_magnitude`는 이동 가능한 최대 음수 거리.
            intended_distance.max(-effective_gap_magnitude)
        }
    }

    pub fn movable_distance_with_collision_direction(
        &self,
        other: &AABB,
        direction: Direction,
        intended_distance: f32,
    ) -> f32 {
        let axis = direction.to_axis();
        let intended_distance = if direction == Direction::Up
            || direction == Direction::South
            || direction == Direction::East
        {
            intended_distance
        } else {
            -intended_distance
        };
        self.movable_distance_with_collision(other, axis, intended_distance)
    }

    /**
     * amount 만큼 확장된 AABB를 반환합니다.
     * 양수라면 max를, 음수라면 min을 확장합니다.
     */
    pub fn expand_by(&self, amount: Vec3f) -> Self {
        let mut new_min = self.min;
        let mut new_max = self.max;

        if amount.0 > 0.0 {
            new_max.0 += amount.0;
        } else if amount.0 < 0.0 {
            new_min.0 += amount.0;
        }

        if amount.1 > 0.0 {
            new_max.1 += amount.1;
        } else if amount.1 < 0.0 {
            new_min.1 += amount.1;
        }

        if amount.2 > 0.0 {
            new_max.2 += amount.2;
        } else if amount.2 < 0.0 {
            new_min.2 += amount.2;
        }

        AABB {
            min: new_min,
            max: new_max,
        }
    }
}
