use enum_dict::{DictKey, OptionalDict, RequiredDict, required_dict};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, DictKey)]
#[enum_dict(rename_all = "lowercase")]
enum Key {
    A = 1,
    B = 0,
}

#[derive(Debug, Deserialize, Serialize)]
struct Data {
    required: RequiredDict<Key, u32>,
    optional: OptionalDict<Key, u32>,
}

#[test]
fn test_serde() {
    let json = r#"{
        "required": {
            "b": 2,
            "a": 1
        },
        "optional": {
            "B": 4,
            "a": 3
        }
    }"#;

    let data: Data = serde_json::from_str(json).unwrap();

    assert_eq!(data.required.len(), 2);
    assert_eq!(data.required[Key::A], 1);
    assert_eq!(data.required[Key::B], 2);
    assert_eq!(data.optional.len(), 1);
    assert_eq!(data.optional[Key::A], Some(3));
    assert_eq!(data.optional[Key::B], None);

    assert_eq!(data.required.to_string(), "{a: 1, b: 2}");
    assert_eq!(data.optional.to_string(), "{a: 3}");

    assert_eq!(
        serde_json::to_string(&data).unwrap(),
        r#"{"required":{"a":1,"b":2},"optional":{"a":3}}"#
    );

    assert_eq!(
        data.required.into_iter().collect::<Vec<_>>(),
        vec![(Key::A, 1), (Key::B, 2)],
    );
    assert_eq!(data.optional.into_iter().collect::<Vec<_>>(), vec![(Key::A, 3)],);
}

#[test]
fn test_validate() {
    let json = r#"{
        "required": {},
        "optional": {
            "A": 3
        }
    }"#;

    let err = serde_json::from_str::<Data>(json).unwrap_err();
    assert_eq!(err.to_string(), "Missing keys: a, b at line 2 column 22");
}

#[test]
fn test_serde_unknown_keys() {
    let json = r#"{
        "unknown_obj": {"nested": [1, 2, {"deep": true}]},
        "unknown_arr": [1, "two", null],
        "unknown_null": null,
        "unknown_str": "not a number",
        "a": 42
    }"#;

    let optional: OptionalDict<Key, u32> = serde_json::from_str(json).unwrap();
    assert_eq!(optional.len(), 1);
    assert_eq!(optional[Key::A], Some(42));
    assert_eq!(optional[Key::B], None);

    let err = serde_json::from_str::<RequiredDict<Key, u32>>(json).unwrap_err();
    assert_eq!(err.to_string(), "Missing keys: b");

    let required_json = r#"{
        "unknown_obj": {"k": "v"},
        "b": 2,
        "unknown_arr": [true, false],
        "a": 1,
        "unknown_null": null
    }"#;

    let required: RequiredDict<Key, u32> = serde_json::from_str(required_json).unwrap();
    assert_eq!(required[Key::A], 1);
    assert_eq!(required[Key::B], 2);
}

#[test]
fn test_serde_unknown_keys_skip_value_deserialization() {
    #[derive(Debug, PartialEq)]
    struct Positive(u32);

    impl<'de> Deserialize<'de> for Positive {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let value = u32::deserialize(deserializer)?;
            if value == 0 {
                return Err(serde::de::Error::custom("must be positive"));
            }
            Ok(Self(value))
        }
    }

    let json = r#"{
        "unknown_invalid": 0,
        "unknown_obj": {"x": 1},
        "a": 1,
        "b": 2
    }"#;

    let optional: OptionalDict<Key, Positive> = serde_json::from_str(json).unwrap();
    assert_eq!(optional[Key::A], Some(Positive(1)));
    assert_eq!(optional[Key::B], Some(Positive(2)));

    let required: RequiredDict<Key, Positive> = serde_json::from_str(json).unwrap();
    assert_eq!(required[Key::A], Positive(1));
    assert_eq!(required[Key::B], Positive(2));
}

#[test]
fn test_macro() {
    let dict_1 = required_dict! {
        Key::A | Key::B => 20,
    };
    let dict_2: RequiredDict<Key, _> = required_dict! {
        | Key::A => 20,
        _ => 20,
    };
    assert_eq!(dict_1, dict_2);
}
