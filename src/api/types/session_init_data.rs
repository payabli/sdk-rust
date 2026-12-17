pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SessionInitData(pub HashMap<String, serde_json::Value>);
