//! Deserialization helpers shared by the Protect models.

use serde::{Deserialize, Deserializer};

/// Read an explicit `null` as the type's default value.
///
/// Use with `#[serde(default, deserialize_with = "super::de::null_to_default")]`
/// so that missing and `null` fields behave the same.
pub(super) fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
