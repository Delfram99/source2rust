use keyvalues_serde::{from_str, to_string_with_key, Error};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Number<T> {
    value: T,
}

#[test]
fn finite_f64_round_trips_preserve_all_bits() {
    for value in [
        0.0,
        -0.0,
        1.2345678901234567,
        1.2345678901234567e100,
        f64::MIN,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
    ] {
        let text = to_string_with_key(&Number { value }, "Settings").unwrap();
        let loaded: Number<f64> = from_str(&text).unwrap();
        assert_eq!(loaded.value.to_bits(), value.to_bits(), "{text}");
    }
}

#[test]
fn f64_input_is_not_narrowed_to_f32() {
    let loaded: Number<f64> = from_str(r#""Settings" { "value" "1.2345678901234567" }"#).unwrap();
    assert_eq!(loaded.value.to_bits(), 1.2345678901234567_f64.to_bits());
}

#[test]
fn non_finite_values_are_rejected_in_both_directions() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            to_string_with_key(&Number { value }, "Settings"),
            Err(Error::NonFiniteFloat(_))
        ));
    }
    for value in ["NaN", "inf", "-inf", "1e999"] {
        let text = format!(r#""Settings" {{ "value" "{value}" }}"#);
        assert!(matches!(
            from_str::<Number<f64>>(&text),
            Err(Error::NonFiniteFloat(_))
        ));
    }
}

#[test]
fn f32_behavior_is_preserved() {
    for value in [0.0_f32, -0.0, 1.25, f32::MIN, f32::MAX, f32::from_bits(1)] {
        let text = to_string_with_key(&Number { value }, "Settings").unwrap();
        let loaded: Number<f32> = from_str(&text).unwrap();
        assert_eq!(loaded.value.to_bits(), value.to_bits(), "{text}");
    }
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(matches!(
            to_string_with_key(&Number { value }, "Settings"),
            Err(Error::NonFiniteFloat(_))
        ));
    }
    assert!(matches!(
        from_str::<Number<f32>>(r#""Settings" { "value" "inf" }"#),
        Err(Error::NonFiniteFloat(_))
    ));
}
