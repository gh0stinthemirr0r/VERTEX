//! EV-TRACKR Data Models

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvTicket {
    pub id: String,
    pub ticket_number: String,
    pub contact_name: String,
    pub contact_number: String,
    pub title: String,
    pub description: String,
    pub status: EvTicketStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EvTicketStatus {
    Open,
    Closed,
}

impl EvTicketStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvTicketStatus::Open => "open",
            EvTicketStatus::Closed => "closed",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "closed" => EvTicketStatus::Closed,
            _ => EvTicketStatus::Open,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEvTicketRequest {
    pub ticket_number: String,
    pub contact_name: String,
    pub contact_number: String,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEvTicketRequest {
    pub ticket_number: Option<String>,
    pub contact_name: Option<String>,
    pub contact_number: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvTicketUpdate {
    pub id: String,
    pub ticket_id: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvAttachment {
    pub id: String,
    pub ticket_id: String,
    pub filename: String,
    pub mime_type: String,
    pub file_path: String,
    pub size: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvTicketStats {
    pub total_open: i32,
    pub total_closed: i32,
    pub closed_this_week: i32,
    pub created_this_week: i32,
}
