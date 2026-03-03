use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Map {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub organiser: Option<String>,
    pub country: Option<String>,
    pub discipline: Option<String>,
    pub relay_leg: Option<String>,
    pub result_list_url: Option<String>,
    pub views: i32,
    pub geocode_status: i32,
    pub protected_until: Option<i64>,
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MapMedia {
    pub id: String,
    pub map_id: String,
    pub map_image: Option<String>,
    pub thumbnail_image: Option<String>,
    pub blank_map_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MapGeometry {
    pub map_id: String,
    pub center_latitude: Option<f64>,
    pub center_longitude: Option<f64>,
    pub corners_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MapSession {
    pub map_id: String,
    pub started_at: Option<i64>,
    pub ended_at: Option<i64>,
    pub distance: Option<f64>,
    pub straight_line_distance: Option<f64>,
    pub elapsed_time: Option<f64>,
}
