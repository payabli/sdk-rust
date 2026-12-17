pub use crate::prelude::*;

/// The component type to render.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SessionComponentType {
    #[serde(rename = "payin")]
    Payin,
}
impl fmt::Display for SessionComponentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Payin => "payin",
        };
        write!(f, "{}", s)
    }
}
