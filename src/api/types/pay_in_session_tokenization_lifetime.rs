pub use crate::prelude::*;

/// How long the saved payment method is valid.
///
/// - `temporary`: valid for 12 hours.
/// - `permanent`: doesn't expire.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionTokenizationLifetime {
    Temporary,
    Permanent,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionTokenizationLifetime {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Temporary => serializer.serialize_str("temporary"),
            Self::Permanent => serializer.serialize_str("permanent"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionTokenizationLifetime {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "temporary" => Ok(Self::Temporary),
            "permanent" => Ok(Self::Permanent),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionTokenizationLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Temporary => write!(f, "temporary"),
            Self::Permanent => write!(f, "permanent"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
