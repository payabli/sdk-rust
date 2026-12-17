pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionConfigMethodsItem {
    Card,
    Ach,
    Check,
    Applepay,
    Googlepay,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionConfigMethodsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Card => serializer.serialize_str("card"),
            Self::Ach => serializer.serialize_str("ach"),
            Self::Check => serializer.serialize_str("check"),
            Self::Applepay => serializer.serialize_str("applepay"),
            Self::Googlepay => serializer.serialize_str("googlepay"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionConfigMethodsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "card" => Ok(Self::Card),
            "ach" => Ok(Self::Ach),
            "check" => Ok(Self::Check),
            "applepay" => Ok(Self::Applepay),
            "googlepay" => Ok(Self::Googlepay),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionConfigMethodsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Card => write!(f, "card"),
            Self::Ach => write!(f, "ach"),
            Self::Check => write!(f, "check"),
            Self::Applepay => write!(f, "applepay"),
            Self::Googlepay => write!(f, "googlepay"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
