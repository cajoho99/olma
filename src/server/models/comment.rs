use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Comment {
    pub id: String,
    pub map_id: String,
    pub name: String,
    pub email: Option<String>,
    pub comment: String,
    pub user_ip: String,
    pub is_approved: i32,
    pub is_spam: i32,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
}
