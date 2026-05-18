//

use borsh::{
    io::{ErrorKind, Result, Write},
    BorshSerialize,
};

use std::convert::TryFrom;

/// Serializes a `serde_json::Value` into a writer using Borsh serialization.
/// 
/// The serialization format is as follows:
/// - Null: 0u8
/// - Bool: 1u8 followed by the boolean value
/// - Number: 2u8 for i64, 3u8 for u64, 4u8 for f64, followed by the number value
/// - String: 5u8 followed by the string value
/// - Array: 6u8 followed by the length of the array (u32) and then each item serialized recursively
/// - Object: 7u8 followed by the number of key-value pairs (u32) and then each key and value serialized recursively
/// 
/// # Arguments
/// * `value` - The `serde_json::Value` to serialize.
/// * `writer` - The writer to which the serialized data will be written.
/// 
/// # Returns
/// A `Result` indicating success or failure of the serialization process.  
/// 
pub fn serialize_value<W: Write>(value: &serde_json::Value, writer: &mut W) -> Result<()> {
    match value {
        serde_json::Value::Null => 0_u8.serialize(writer),
        serde_json::Value::Bool(b) => {
            1_u8.serialize(writer)?;
            b.serialize(writer)
        }
        serde_json::Value::Number(n) => {
            2_u8.serialize(writer)?;
            serialize_number(n, writer)
        }
        serde_json::Value::String(s) => {
            3_u8.serialize(writer)?;
            s.serialize(writer)
        }
        serde_json::Value::Array(a) => {
            4_u8.serialize(writer)?;
            serialize_array(a, writer)
        }
        serde_json::Value::Object(o) => {
            5_u8.serialize(writer)?;
            serialize_map(o, writer)
        }
    }
}

/// Serializes a JSON number into a writer using Borsh serialization. The first byte indicates the type of the number:
/// 0 for u64, 1 for i64, and 2 for f64. The number value follows the type byte.
/// 
/// # Arguments
/// * `number` - The JSON number to serialize.
/// * `writer` - The writer to which the serialized data will be written.
/// 
/// # Returns
/// A `Result` indicating success or failure of the serialization process.
///
fn serialize_number<W: Write>(number: &serde_json::Number, writer: &mut W) -> Result<()> {
    // A JSON number can either be a non-negative integer (represented in
    // serde_json by a u64), a negative integer (by an i64), or a non-integer
    // (by an f64).
    // We identify these cases with the following single-byte discriminants:
    // 0 - u64
    // 1 - i64
    // 2 - f64
    if let Some(u) = number.as_u64() {
        0_u8.serialize(writer)?;
        return u.serialize(writer);
    }

    if let Some(i) = number.as_i64() {
        1_u8.serialize(writer)?;
        return i.serialize(writer);
    }

    if let Some(f) = number.as_f64() {
        2_u8.serialize(writer)?;
        return f.serialize(writer);
    }

    // technically, it should not be unreachable, but an error instead,
    // as assumption about unreachable depends on private implementation detail
    // but it's fine to leave it be unreachable! for an example
    unreachable!("number is neither a u64, i64, nor f64");
}

/// Serializes a JSON array into a writer using Borsh serialization.   
/// 
/// # Arguments
/// * `array` - The JSON array to serialize.
/// * `writer` - The writer to which the serialized data will be written.
/// 
/// # Returns
/// A `Result` indicating success or failure of the serialization process.
///
fn serialize_array<W: Write>(array: &Vec<serde_json::Value>, writer: &mut W) -> Result<()> {
    // The implementation here is very similar to that of Vec<V>.
    writer.write_all(
        &(u32::try_from(array.len()).map_err(|_| ErrorKind::InvalidData)?).to_le_bytes(),
    )?;
    for item in array {
        serialize_value(&item, writer)?;
    }
    Ok(())
}

/// Serializes a JSON object (map) into a writer using Borsh serialization.
/// 
/// # Arguments
/// * `map` - The JSON object to serialize.
/// * `writer` - The writer to which the serialized data will be written.
/// 
/// # Returns
/// A `Result` indicating success or failure of the serialization process.
///
fn serialize_map<W: Write>(
    map: &serde_json::Map<String, serde_json::Value>,
    writer: &mut W,
) -> Result<()> {
    // The implementation here is very similar to that of BTreeMap<K, V>.
    u32::try_from(map.len())
        .map_err(|_| ErrorKind::InvalidData)?
        .serialize(writer)?;

    for (key, value) in map {
        key.serialize(writer)?;
        serialize_value(&value, writer)?;
    }

    Ok(())
}

