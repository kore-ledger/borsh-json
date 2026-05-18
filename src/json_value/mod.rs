//

mod serialize;
mod deserialize;

use deserialize::deserialize_value;
use serialize::serialize_value;

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A wrapper around `serde_json::Value` that implements Borsh serialization and deserialization.
#[derive(
    Clone, 
    Debug, 
    PartialEq, 
    Eq, 
    BorshSerialize, 
    BorshDeserialize, 
    Serialize, 
    Deserialize
)]
pub struct BorshJsonValue(
    #[borsh(
        serialize_with = "serialize_value",
        deserialize_with = "deserialize_value"
    )]
    pub Value
);

impl Default for BorshJsonValue {
    fn default() -> Self {
        BorshJsonValue(Value::Null)
    }
}

impl PartialOrd for BorshJsonValue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BorshJsonValue {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let self_str = serde_json::to_string(&self.0).unwrap_or_default();
        let other_str = serde_json::to_string(&other.0).unwrap_or_default();
        self_str.cmp(&other_str)
    }
}

impl From<Value> for BorshJsonValue { 
    fn from(value: Value) -> Self {
        BorshJsonValue(value)
    }
}

impl From<BorshJsonValue> for Value {
    fn from(borsh_json_value: BorshJsonValue) -> Self {
        borsh_json_value.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use borsh::{BorshDeserialize, BorshSerialize};

    #[derive(Clone, Debug, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
    struct TestCase {
        pub wrapper: BorshJsonValue,
    }

    #[test]
    fn test_borsh_json_value() {
        let json_value = serde_json::json!({
            "name": "Alice",
            "age": 30,
            "is_student": false,
            "scores": [85.5, 90.0, 78.0],
            "address": {
                "street": "123 Main St",
                "city": "Anytown",
                "zip": "12345"
            },
            "null_value": null
        });

        let example = TestCase {
            wrapper: json_value.clone().into(),
        };


        let serialized = borsh::to_vec(&example).expect("Failed to serialize");
        let deserialized: TestCase = borsh::from_slice(&serialized).expect("Failed to deserialize");

        assert_eq!(json_value, deserialized.wrapper.0);
    }
}