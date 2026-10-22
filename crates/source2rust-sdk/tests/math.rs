use source2rust_sdk::prelude::{QAngle, Vector, Vector2D, Vector4D};

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.00001, "expected {expected}, got {actual}");
}

fn vector_close(actual: Vector, expected: Vector) {
    close(actual.x, expected.x);
    close(actual.y, expected.y);
    close(actual.z, expected.z);
}

#[test]
fn vector_arithmetic_and_geometry() {
    let start = Vector::new(10.0, -20.0, 30.0);
    let offset = Vector::new(3.0, 4.0, 12.0);
    let end = start + offset;
    assert_eq!(end - start, offset);
    close(start.distance(end), 13.0);
    close(start.distance_squared(end), 169.0);
    close(start.distance_2d(end), 5.0);
    close(start.distance_2d_squared(end), 25.0);
    close(offset.dot(Vector::new(-4.0, 3.0, 0.0)), 0.0);
    vector_close(Vector::X.cross(Vector::Y), Vector::Z);
    vector_close(Vector::Y.cross(Vector::X), -Vector::Z);
    vector_close(offset.cross(offset), Vector::ZERO);

    let mut value = start;
    value += offset;
    value -= start;
    value *= 4.0;
    value /= 2.0;
    assert_eq!(value, 2.0 * offset);
    assert_eq!(value / 2.0, offset);
    assert_eq!(start.lerp(end, 0.5), start + offset * 0.5);
    assert_eq!(start.lerp(end, 2.0), start + offset * 2.0);
}

#[test]
fn normalization_handles_zero_and_extreme_finite_values() {
    let mut zero = Vector::ZERO;
    assert_eq!(zero.normalize(), 0.0);
    assert!(zero.is_zero());

    let original = Vector::new(3.0, 4.0, 12.0);
    let mut direction = original;
    close(direction.normalize(), 13.0);
    close(direction.length(), 1.0);
    vector_close(direction, original.normalized());

    // Squaring can overflow or underflow even when every component is finite.
    for magnitude in [f32::MAX, 1.0e20, 1.0e-22, f32::MIN_POSITIVE, f32::from_bits(1)] {
        let mut direction = Vector::new(magnitude, -magnitude, magnitude);
        direction.normalize();
        assert!(direction.is_finite());
        close(direction.length(), 1.0);
        close(direction.x, 1.0 / 3.0_f32.sqrt());
        close(direction.y, -direction.x);
        close(direction.z, direction.x);
    }

    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let value = Vector::new(invalid, 0.0, 0.0);
        assert!(!value.is_finite());
        assert!(!value.normalized().is_finite());
    }
}

#[test]
fn vector_dimensions_include_every_component() {
    let v2 = Vector2D::new(3.0, 4.0);
    assert_eq!(v2.length_squared(), 25.0);
    close(v2.length(), 5.0);
    close(v2.dot(Vector2D::new(-4.0, 3.0)), 0.0);
    close(v2.normalized().length(), 1.0);
    assert_eq!(Vector2D::ZERO.normalized(), Vector2D::ZERO);
    assert_eq!(v2.distance_squared(-v2), 100.0);
    assert_eq!(v2.lerp(-v2, 0.5), Vector2D::ZERO);

    let v4 = Vector4D::new(1.0, 2.0, 2.0, 4.0);
    assert_eq!(v4.length_squared(), 25.0);
    close(v4.length(), 5.0);
    close(v4.dot(Vector4D::new(0.0, 0.0, 0.0, 1.0)), 4.0);
    close(v4.normalized().length(), 1.0);
    assert_eq!(Vector4D::ZERO.normalized(), Vector4D::ZERO);
    assert_eq!(v4.distance_squared(-v4), 100.0);
    assert_eq!(v4.lerp(-v4, 0.5), Vector4D::ZERO);
}

#[test]
fn directions_use_source_pitch_yaw_and_roll_conventions() {
    let (forward, right, up) = QAngle::ZERO.to_vectors();
    vector_close(forward, Vector::X);
    vector_close(right, -Vector::Y);
    vector_close(up, Vector::Z);
    vector_close(QAngle::new(90.0, 0.0, 0.0).forward(), -Vector::Z);
    vector_close(QAngle::new(-90.0, 0.0, 0.0).forward(), Vector::Z);
    vector_close(QAngle::new(0.0, 90.0, 0.0).forward(), Vector::Y);
    vector_close(QAngle::new(0.0, 180.0, 0.0).forward(), -Vector::X);
    let (forward, right, up) = QAngle::new(0.0, 0.0, 90.0).to_vectors();
    vector_close(forward, Vector::X);
    vector_close(right, -Vector::Z);
    vector_close(up, -Vector::Y);
}

#[test]
fn basis_is_orthonormal_and_direction_round_trips() {
    for pitch in [-90.0, -45.0, 0.0, 30.0, 90.0] {
        for yaw in [-180.0, -30.0, 0.0, 90.0, 270.0, 720.0] {
            for roll in [-90.0, 0.0, 60.0, 180.0] {
                let angles = QAngle::new(pitch, yaw, roll);
                let (forward, right, up) = angles.to_vectors();
                close(forward.length(), 1.0);
                close(right.length(), 1.0);
                close(up.length(), 1.0);
                close(forward.dot(right), 0.0);
                close(forward.dot(up), 0.0);
                close(right.dot(up), 0.0);
                vector_close(forward.cross(right), -up);
                vector_close(angles.forward(), forward);
                vector_close((forward * 123.0).to_angles().forward(), forward);
            }
        }
    }
}

#[test]
fn direction_angles_match_source_vertical_and_zero_cases() {
    assert_eq!(Vector::X.to_angles(), QAngle::ZERO);
    assert_eq!(Vector::Y.to_angles(), QAngle::new(0.0, 90.0, 0.0));
    assert_eq!((-Vector::Y).to_angles(), QAngle::new(0.0, 270.0, 0.0));
    assert_eq!(Vector::Z.to_angles(), QAngle::new(270.0, 0.0, 0.0));
    assert_eq!((-Vector::Z).to_angles(), QAngle::new(90.0, 0.0, 0.0));
    assert_eq!(Vector::ZERO.to_angles(), QAngle::new(90.0, 0.0, 0.0));
}

#[test]
fn angle_wrapping_preserves_boundaries_and_does_not_clamp_pitch() {
    assert_eq!(QAngle::new(540.0, -540.0, 1080.0).normalized(), QAngle::new(180.0, -180.0, 0.0));
    assert_eq!(QAngle::new(190.0, -190.0, 360.0).normalized(), QAngle::new(-170.0, 170.0, 0.0));
    assert_eq!(QAngle::new(120.0, 180.0, -180.0).normalized(), QAngle::new(120.0, 180.0, -180.0));
    let tiny = QAngle::new(1.0e-10, -1.0e-10, 0.0);
    assert_eq!(tiny.normalized(), tiny);
    let mut value = QAngle::new(10.0, 20.0, 30.0);
    value += QAngle::new(0.0, 360.0, 0.0);
    value *= 2.0;
    value /= 2.0;
    value.normalize();
    assert_eq!(value, QAngle::new(10.0, 20.0, 30.0));
    assert_eq!(value - value, QAngle::ZERO);
    assert!(!QAngle::new(f32::INFINITY, f32::NAN, 0.0).normalized().is_finite());
}
