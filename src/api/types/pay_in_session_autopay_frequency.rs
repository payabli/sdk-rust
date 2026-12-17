pub use crate::prelude::*;

/// How often the recurring payment runs.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionAutopayFrequency {
    Weekly,
    Every2Weeks,
    Monthly,
    Every3Months,
    Every6Months,
    Annually,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionAutopayFrequency {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Weekly => serializer.serialize_str("weekly"),
            Self::Every2Weeks => serializer.serialize_str("every2weeks"),
            Self::Monthly => serializer.serialize_str("monthly"),
            Self::Every3Months => serializer.serialize_str("every3months"),
            Self::Every6Months => serializer.serialize_str("every6months"),
            Self::Annually => serializer.serialize_str("annually"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionAutopayFrequency {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "weekly" => Ok(Self::Weekly),
            "every2weeks" => Ok(Self::Every2Weeks),
            "monthly" => Ok(Self::Monthly),
            "every3months" => Ok(Self::Every3Months),
            "every6months" => Ok(Self::Every6Months),
            "annually" => Ok(Self::Annually),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionAutopayFrequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Weekly => write!(f, "weekly"),
            Self::Every2Weeks => write!(f, "every2weeks"),
            Self::Monthly => write!(f, "monthly"),
            Self::Every3Months => write!(f, "every3months"),
            Self::Every6Months => write!(f, "every6months"),
            Self::Annually => write!(f, "annually"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
