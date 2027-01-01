use serde::Deserialize;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr};
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IpAddress(pub IpAddr);

impl IpAddress {
    pub fn new(addr: impl Into<IpAddr>) -> Self {
        IpAddress(addr.into())
    }
}

impl fmt::Display for IpAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Default for IpAddress {
    fn default() -> Self {
        IpAddress(Ipv4Addr::UNSPECIFIED.into())
    }
}

impl<'de> Deserialize<'de> for IpAddress {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let addr = IpAddr::from_str(&s).map_err(serde::de::Error::custom)?;
        Ok(IpAddress(addr))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct MacAddress(pub String);

impl MacAddress {
    pub fn new(mac: impl Into<String>) -> Self {
        MacAddress(mac.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for MacAddress {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(MacAddress(s))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Timestamp(pub i64);

impl Timestamp {
    pub fn as_secs(&self) -> i64 {
        self.0
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let n = i64::deserialize(deserializer)?;
        Ok(Timestamp(n))
    }
}

/// Who created an entity. Most write endpoints accept only user-defined ones.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Origin {
    UserDefined,
    SystemDefined,
    Derived,
    Orchestrated,
    #[serde(other)]
    Unknown,
}

/// Entity metadata (`metadata`) on Network API resources.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
pub struct EntityMetadata {
    pub origin: Origin,
}
