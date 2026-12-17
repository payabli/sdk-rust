pub use crate::prelude::*;

/// The bank account type the component pre-selects. It must be one of
/// `ach.allowedAccountTypes`. If you leave it out, the component selects
/// the first allowed account type. Not available for `auth` or
/// `autopay`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionDefaultsAchAccountType {
    Checking,
    Savings,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionDefaultsAchAccountType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Checking => serializer.serialize_str("checking"),
            Self::Savings => serializer.serialize_str("savings"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionDefaultsAchAccountType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "checking" => Ok(Self::Checking),
            "savings" => Ok(Self::Savings),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionDefaultsAchAccountType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Checking => write!(f, "checking"),
            Self::Savings => write!(f, "savings"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
