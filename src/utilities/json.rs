use serde::{Deserialize, Deserializer};

pub fn bool_from_int<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    // We try to deserialize into an i64 first
    let val: i64 = Deserialize::deserialize(deserializer)?;
    match val {
        0 => Ok(false),
        1 => Ok(true),
        _ => Ok(true), // Or handle other numbers as you see fit
    }
}