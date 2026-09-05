use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct EcoOpening {
    pub eco: String,
    pub name: String,
    pub moves: String,
}