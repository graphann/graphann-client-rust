//! Decoding of `null` collections.

use serde::{Deserialize, Deserializer};

/// Reads `null` as the empty value. The server encodes an unset list as `null`.
pub(crate) fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}
