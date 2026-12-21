use serde::{Deserialize, Serialize};

pub const MECHANISMS_VERSION: &str = "1";
pub mod attribute;
pub mod camera;
pub mod composition;
pub mod conversation;
pub mod develop;
pub mod dimension_guide;
pub mod editing;
pub mod illustration;
pub mod item;
pub mod label;
pub mod live;
pub mod measuring;
pub mod output;
pub mod photo;
pub mod property_rule;
pub mod publish;
pub mod remote;
pub mod research;
pub mod session;
pub mod storage;
pub mod studio;
pub mod tape;
pub mod template;
pub mod work;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthItem {
    pub code: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub items: Vec<HealthItem>,
}
