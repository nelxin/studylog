use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct StudySession {
    pub id: u64,
    pub course: String,
    pub topic: String,
    pub description: Option<String>,
    pub duration_minute: u32,
    pub date: NaiveDate,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StudyLogData {
    pub next_id: u64,
    pub sessions: Vec<StudySession>,
}
