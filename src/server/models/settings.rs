use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Settings {
    pub key: String,
    pub value: String,
    pub value_type: String,
    pub updated_at: i64,
}
