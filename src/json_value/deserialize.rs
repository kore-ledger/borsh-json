//

use borsh::{
    io::{Error, ErrorKind, Read, Result},
    BorshDeserialize,
};

/// this is copy-paste of https://github.com/near/borsh-rs/blob/master/borsh/src/de/hint.rs#L2-L5
fn hint_cautious<T>(hint: u32) -> usize {
    let el_size = core::mem::size_of::<T>() as u32;
    core::cmp::max(core::cmp::min(hint, 4096 / el_size), 1) as usize
}

/// Deserializes a `serde_json::Value` from a reader using Borsh deserialization.
/// 
/// The deserialization format is as follows:
/// - Null: 0u8
/// - Bool: 1u8 followed by the boolean value
/// - Number: 2u8 for i64, 3u8 for u64, 4u8 for f64, followed by the number value
/// - String: 5u8 followed by the string value
/// - Array: 6u8 followed by the length of the array (u32) and then each item deserialized 
/// recursively
/// - Object: 7u8 followed by the number of key-value pairs (u32) and then each key and value 
/// deserialized recursively
/// 
/// # Arguments
/// * `reader` - The reader from which the serialized data will be read.
/// 
/// # Returns
/// A `Result` containing the deserialized `serde_json::Value` or an error if the deserialization 
/// process fails.  
///
pub fn deserialize_value<R: Read>(reader: &mut R) -> Result<serde_json::Value> {
    let flag: u8 = BorshDeserialize::deserialize_reader(reader)?;
    match flag {
        0 => Ok(serde_json::Value::Null),
        1 => {
            let b: bool = BorshDeserialize::deserialize_reader(reader)?;
            Ok(serde_json::Value::Bool(b))
        }
        2 => {
            let n: serde_json::Number = deserialize_number(reader)?;
            Ok(serde_json::Value::Number(n))
        }
        3 => {
            let s: String = BorshDeserialize::deserialize_reader(reader)?;
            Ok(serde_json::Value::String(s))
        }
        4 => {
            let a: Vec<serde_json::Value> = deserialize_array(reader)?;
            Ok(serde_json::Value::Array(a))
        }
        5 => {
            let o: serde_json::Map<_, _> = deserialize_map(reader)?;
            Ok(serde_json::Value::Object(o))
        }
        _ => {
            let msg = format!(
                "Invalid JSON value representation: {}. The first byte must be 0-5",
                flag
            );

            Err(Error::new(ErrorKind::InvalidData, msg))
        }
    }
}

/// Deserializes a JSON number from the reader. The first byte indicates the type of the number:
/// 0 for u64, 1 for i64, and 2 for f64. The number value follows the type byte.
/// 
/// # Arguments
/// * `reader` - The reader from which the serialized data will be read.
/// 
/// # Returns
/// A `Result` containing the deserialized `serde_json::Number` or an error if the deserialization 
/// process fails.  
///
fn deserialize_number<R: Read>(reader: &mut R) -> Result<serde_json::Number> {
    let flag: u8 = BorshDeserialize::deserialize_reader(reader)?;
    match flag {
        0 => {
            let u: u64 = BorshDeserialize::deserialize_reader(reader)?;
            Ok(u.into())
        }
        1 => {
            let i: i64 = BorshDeserialize::deserialize_reader(reader)?;
            Ok(i.into())
        }
        2 => {
            let f: f64 = BorshDeserialize::deserialize_reader(reader)?;
            // This returns None if the number is a NaN or +/-Infinity,
            // which are not valid JSON numbers.
            serde_json::Number::from_f64(f).ok_or_else(|| {
                let msg = format!("Invalid JSON number: {}", f);

                Error::new(ErrorKind::InvalidData, msg)
            })
        }
        _ => {
            let msg = format!(
                "Invalid JSON number representation: {}. The first byte must be 0-2",
                flag
            );

            Err(Error::new(ErrorKind::InvalidData, msg))
        }
    }
}

/// Deserializes a JSON array from the reader. The first byte indicates the type (4u8 for array),
/// followed by the length of the array (u32) and then each item deserialized recursively.
/// 
/// # Arguments
/// * `reader` - The reader from which the serialized data will be read.
/// 
/// # Returns
/// A `Result` containing the deserialized `Vec<serde_json::Value>` or an error if the 
/// deserialization process fails.
///
fn deserialize_array<R: Read>(reader: &mut R) -> Result<Vec<serde_json::Value>> {
    // The implementation here is very similar to that of Vec<V>.
    let len = u32::deserialize_reader(reader)?;
    let mut result = Vec::with_capacity(hint_cautious::<(String, serde_json::Value)>(len));
    for _ in 0..len {
        let value = deserialize_value(reader)?;
        result.push(value);
    }
    Ok(result)
}

/// Deserializes a JSON object (map) from the reader. The first byte indicates the type (5u8 for 
/// object), followed by the length of the map (u32) and then each key-value pair deserialized 
/// recursively.
/// 
/// # Arguments
/// * `reader` - The reader from which the serialized data will be read.
/// 
/// # Returns
/// A `Result` containing the deserialized `serde_json::Map<String, serde_json::Value>` or an 
/// error if the deserialization process fails.
///
fn deserialize_map<R: Read>(
    reader: &mut R,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    // The implementation here is very similar to that of BTreeMap<K, V>.

    let vec: Vec<(String, serde_json::Value)> = {
        // The implementation here is very similar to that of Vec<(K, V)>.
        let len = u32::deserialize_reader(reader)?;
        let mut result =
            Vec::with_capacity(hint_cautious::<(String, serde_json::Value)>(len));
        for _ in 0..len {
            let pair = {
                let key = String::deserialize_reader(reader)?;
                let value = deserialize_value(reader)?;
                (key, value)
            };
            result.push(pair);
        }
        result
    };

    Ok(vec.into_iter().collect())
}
