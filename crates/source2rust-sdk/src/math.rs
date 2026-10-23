//! Allocation-free vector and Euler angle math. No host API or game thread is required.
//!
//! These are the same value types exported by [`crate::schema`]. Operations work on
//! local copies; changing a vector returned by a schema getter does not write it back.
//! Angles use Source's conventions: degrees, `x` = pitch (positive down), `y` = yaw,
//! `z` = roll. At zero angles, forward is +X, right is -Y, and up is +Z.
//!
//! ```
//! use source2rust_sdk::math::{QAngle, Vector};
//!
//! let origin = Vector::new(100.0, 200.0, 64.0);
//! let view = QAngle::new(0.0, 90.0, 0.0);
//! let end = origin + view.forward() * 500.0;
//! let direction = (end - origin).normalized();
//! assert!((direction.y - 1.0).abs() < 0.00001);
//!
//! // Compare squared distances to avoid a square root.
//! assert!(origin.distance_squared(end) <= 600.0 * 600.0);
//! let (forward, right, up) = view.to_vectors();
//! ```

pub use crate::schema::{QAngle, Vector, Vector2D, Vector4D};

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

macro_rules! arithmetic {
    ($name:ident, $($field:ident),+) => {
        impl $name {
            /// All components set to zero.
            pub const ZERO: Self = Self { $($field: 0.0),+ };

            #[inline]
            /// Tests exact zero in every component; this is not an epsilon comparison.
            pub const fn is_zero(self) -> bool {
                $(self.$field == 0.0)&&+
            }

            #[inline]
            /// Whether every component is finite (neither NaN nor infinity).
            pub const fn is_finite(self) -> bool {
                $(self.$field.is_finite())&&+
            }
        }

        impl Add for $name {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self { $($field: self.$field + rhs.$field),+ }
            }
        }

        impl AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                $(self.$field += rhs.$field;)+
            }
        }

        impl Sub for $name {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self { $($field: self.$field - rhs.$field),+ }
            }
        }

        impl SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$field -= rhs.$field;)+
            }
        }

        impl Neg for $name {
            type Output = Self;

            #[inline]
            fn neg(self) -> Self {
                Self { $($field: -self.$field),+ }
            }
        }

        impl Mul<f32> for $name {
            type Output = Self;

            #[inline]
            fn mul(self, rhs: f32) -> Self {
                Self { $($field: self.$field * rhs),+ }
            }
        }

        impl Mul<$name> for f32 {
            type Output = $name;

            #[inline]
            fn mul(self, rhs: $name) -> $name {
                rhs * self
            }
        }

        impl MulAssign<f32> for $name {
            #[inline]
            fn mul_assign(&mut self, rhs: f32) {
                $(self.$field *= rhs;)+
            }
        }

        impl Div<f32> for $name {
            type Output = Self;

            #[inline]
            fn div(self, rhs: f32) -> Self {
                Self { $($field: self.$field / rhs),+ }
            }
        }

        impl DivAssign<f32> for $name {
            #[inline]
            fn div_assign(&mut self, rhs: f32) {
                $(self.$field /= rhs;)+
            }
        }
    };
}

arithmetic!(Vector2D, x, y);
arithmetic!(Vector, x, y, z);
arithmetic!(Vector4D, x, y, z, w);
arithmetic!(QAngle, x, y, z);

macro_rules! vector_math {
    ($name:ident, $first:ident, $($field:ident),+) => {
        impl $name {
            #[inline]
            /// Constructs a vector from components in axis order.
            pub const fn new($first: f32, $($field: f32),+) -> Self {
                Self { $first, $($field),+ }
            }

            #[inline]
            /// Returns the dot product.
            pub const fn dot(self, other: Self) -> f32 {
                self.$first * other.$first $(+ self.$field * other.$field)+
            }

            /// Squared Euclidean length, without a square root.
            #[inline]
            pub const fn length_squared(self) -> f32 {
                self.dot(self)
            }

            #[inline]
            /// Returns Euclidean length.
            pub fn length(self) -> f32 {
                self.length_squared().sqrt()
            }

            #[inline]
            /// Returns squared Euclidean distance, avoiding a square root.
            pub fn distance_squared(self, other: Self) -> f32 {
                (self - other).length_squared()
            }

            #[inline]
            /// Returns Euclidean distance to another vector.
            pub fn distance(self, other: Self) -> f32 {
                (self - other).length()
            }

            /// Normalizes in place and returns the previous length. Zero stays zero.
            /// Very small/large finite vectors are rescaled to avoid squared-length
            /// underflow/overflow. Non-finite inputs produce non-finite results.
            #[inline]
            pub fn normalize(&mut self) -> f32 {
                let squared = self.length_squared();
                if squared.is_normal() {
                    let length = squared.sqrt();
                    *self *= length.recip();
                    return length;
                }

                let scale = self.$first.abs()$(.max(self.$field.abs()))+;
                if scale == 0.0 && self.is_zero() {
                    *self = Self::ZERO;
                    return 0.0;
                }
                let scaled = *self / scale;
                let length = scaled.length();
                *self = scaled / length;
                scale * length
            }

            /// Returns a normalized copy. Zero stays zero; see [`Self::normalize`].
            #[must_use]
            #[inline]
            /// Returns a copy normalized using this type's `normalize` policy.
            pub fn normalized(mut self) -> Self {
                self.normalize();
                self
            }

            /// Linear interpolation. `amount` is not clamped to 0..=1.
            #[must_use]
            #[inline]
            pub fn lerp(self, other: Self, amount: f32) -> Self {
                self + (other - self) * amount
            }
        }
    };
}

vector_math!(Vector2D, x, y);
vector_math!(Vector, x, y, z);
vector_math!(Vector4D, x, y, z, w);

impl Vector {
    /// Unit vector along positive X.
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    /// Unit vector along positive Y.
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    /// Unit vector along positive Z.
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    #[must_use]
    #[inline]
    /// Returns the three-dimensional cross product.
    pub const fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Squared length in the XY plane; ignores Z.
    #[inline]
    pub const fn length_2d_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    /// Returns length in the XY plane, ignoring Z.
    pub fn length_2d(self) -> f32 {
        self.length_2d_squared().sqrt()
    }

    #[inline]
    /// Returns squared XY-plane distance, ignoring Z.
    pub fn distance_2d_squared(self, other: Self) -> f32 {
        (self - other).length_2d_squared()
    }

    #[inline]
    /// Returns XY-plane distance, ignoring Z.
    pub fn distance_2d(self, other: Self) -> f32 {
        (self - other).length_2d()
    }

    /// Converts a forward direction to pitch/yaw in degrees in 0..=360, with zero roll.
    /// Matches Source's `VectorAngles`: vertical directions use zero yaw,
    /// +Z gives pitch 270, -Z gives 90, and the zero vector also gives pitch 90.
    #[must_use]
    #[inline]
    pub fn to_angles(self) -> QAngle {
        if self.x == 0.0 && self.y == 0.0 {
            return QAngle::new(if self.z > 0.0 { 270.0 } else { 90.0 }, 0.0, 0.0);
        }
        let pitch = (-self.z).atan2(self.length_2d()).to_degrees();
        let yaw = self.y.atan2(self.x).to_degrees();
        QAngle::new(
            if pitch < 0.0 { pitch + 360.0 } else { pitch },
            if yaw < 0.0 { yaw + 360.0 } else { yaw },
            0.0,
        )
    }
}

impl QAngle {
    /// Creates Euler angles in degrees: pitch (+down), yaw (+towards Y), roll.
    #[inline]
    pub const fn new(pitch: f32, yaw: f32, roll: f32) -> Self {
        Self { x: pitch, y: yaw, z: roll }
    }

    /// Wraps each component to -180..=180 degrees, preserving the sign at +/-180.
    /// This does not clamp player view angles or compose rotations.
    #[inline]
    pub fn normalize(&mut self) {
        self.x = normalize_degrees(self.x);
        self.y = normalize_degrees(self.y);
        self.z = normalize_degrees(self.z);
    }

    #[must_use]
    #[inline]
    /// Returns a copy normalized using this type's `normalize` policy.
    pub fn normalized(mut self) -> Self {
        self.normalize();
        self
    }

    /// Returns the unit forward direction, without calculating right/up or roll.
    #[must_use]
    #[inline]
    pub fn forward(self) -> Vector {
        let (pitch_sin, pitch_cos) = self.x.to_radians().sin_cos();
        let (yaw_sin, yaw_cos) = self.y.to_radians().sin_cos();
        Vector::new(pitch_cos * yaw_cos, pitch_cos * yaw_sin, -pitch_sin)
    }

    /// Returns `(forward, right, up)`, including roll, like Source's `AngleVectors`.
    #[must_use]
    #[inline]
    pub fn to_vectors(self) -> (Vector, Vector, Vector) {
        let (pitch_sin, pitch_cos) = self.x.to_radians().sin_cos();
        let (yaw_sin, yaw_cos) = self.y.to_radians().sin_cos();
        let (roll_sin, roll_cos) = self.z.to_radians().sin_cos();
        (
            Vector::new(pitch_cos * yaw_cos, pitch_cos * yaw_sin, -pitch_sin),
            Vector::new(
                roll_cos * yaw_sin - roll_sin * pitch_sin * yaw_cos,
                -roll_cos * yaw_cos - roll_sin * pitch_sin * yaw_sin,
                -roll_sin * pitch_cos,
            ),
            Vector::new(
                roll_sin * yaw_sin + roll_cos * pitch_sin * yaw_cos,
                -roll_sin * yaw_cos + roll_cos * pitch_sin * yaw_sin,
                roll_cos * pitch_cos,
            ),
        )
    }
}

#[inline]
fn normalize_degrees(value: f32) -> f32 {
    let wrapped = value % 360.0;
    if wrapped > 180.0 {
        wrapped - 360.0
    } else if wrapped < -180.0 {
        wrapped + 360.0
    } else {
        wrapped
    }
}
