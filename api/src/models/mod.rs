use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct MapDto {
    pub id: i64,
    pub name: String,
}
