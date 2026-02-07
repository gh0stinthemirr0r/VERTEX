//! EV-TRACKR Tauri Commands

use super::db::{ensure_db, get_ev_attachments_dir, get_pool};
use super::models::*;
use super::{docx_service, pdf_service};
use chrono::{Duration, Utc};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

// ══════════════════════════════════════════════════════════════════════════════
// Ticket Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub async fn ev_get_all_tickets() -> Result<Vec<EvTicket>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let rows = sqlx::query_as::<_, EvTicketRow>(
        "SELECT id, ticket_number, contact_name, contact_number, title, description,
                status, created_at, updated_at, closed_at
         FROM ev_tickets
         ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_get_active_tickets() -> Result<Vec<EvTicket>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let rows = sqlx::query_as::<_, EvTicketRow>(
        "SELECT id, ticket_number, contact_name, contact_number, title, description,
                status, created_at, updated_at, closed_at
         FROM ev_tickets
         WHERE status = 'open'
         ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_get_archived_tickets() -> Result<Vec<EvTicket>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let rows = sqlx::query_as::<_, EvTicketRow>(
        "SELECT id, ticket_number, contact_name, contact_number, title, description,
                status, created_at, updated_at, closed_at
         FROM ev_tickets
         WHERE status = 'closed'
         ORDER BY closed_at DESC"
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_get_ticket_by_id(id: String) -> Result<Option<EvTicket>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let row = sqlx::query_as::<_, EvTicketRow>(
        "SELECT id, ticket_number, contact_name, contact_number, title, description,
                status, created_at, updated_at, closed_at
         FROM ev_tickets
         WHERE id = ?"
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(row.map(|r| r.into()))
}

#[tauri::command]
pub async fn ev_create_ticket(request: CreateEvTicketRequest) -> Result<EvTicket, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    sqlx::query(
        "INSERT INTO ev_tickets (id, ticket_number, contact_name, contact_number, title, description, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 'open', ?, ?)"
    )
    .bind(&id)
    .bind(&request.ticket_number)
    .bind(&request.contact_name)
    .bind(&request.contact_number)
    .bind(&request.title)
    .bind(&request.description)
    .bind(&now_str)
    .bind(&now_str)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(EvTicket {
        id,
        ticket_number: request.ticket_number,
        contact_name: request.contact_name,
        contact_number: request.contact_number,
        title: request.title,
        description: request.description,
        status: EvTicketStatus::Open,
        created_at: now,
        updated_at: now,
        closed_at: None,
    })
}

#[tauri::command]
pub async fn ev_update_ticket(id: String, request: UpdateEvTicketRequest) -> Result<EvTicket, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let now = Utc::now();
    let now_str = now.to_rfc3339();

    // Get current ticket
    let current = ev_get_ticket_by_id(id.clone()).await?
        .ok_or_else(|| "Ticket not found".to_string())?;

    let ticket_number = request.ticket_number.unwrap_or(current.ticket_number);
    let contact_name = request.contact_name.unwrap_or(current.contact_name);
    let contact_number = request.contact_number.unwrap_or(current.contact_number);
    let title = request.title.unwrap_or(current.title);
    let description = request.description.unwrap_or(current.description);

    sqlx::query(
        "UPDATE ev_tickets SET ticket_number = ?, contact_name = ?, contact_number = ?,
         title = ?, description = ?, updated_at = ? WHERE id = ?"
    )
    .bind(&ticket_number)
    .bind(&contact_name)
    .bind(&contact_number)
    .bind(&title)
    .bind(&description)
    .bind(&now_str)
    .bind(&id)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    ev_get_ticket_by_id(id).await?.ok_or_else(|| "Ticket not found".to_string())
}

#[tauri::command]
pub async fn ev_update_ticket_status(id: String, status: String) -> Result<EvTicket, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let now = Utc::now();
    let now_str = now.to_rfc3339();
    let new_status = EvTicketStatus::from_str(&status);

    let closed_at: Option<String> = if new_status == EvTicketStatus::Closed {
        Some(now_str.clone())
    } else {
        None
    };

    sqlx::query(
        "UPDATE ev_tickets SET status = ?, updated_at = ?, closed_at = ? WHERE id = ?"
    )
    .bind(new_status.as_str())
    .bind(&now_str)
    .bind(&closed_at)
    .bind(&id)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    ev_get_ticket_by_id(id).await?.ok_or_else(|| "Ticket not found".to_string())
}

#[tauri::command]
pub async fn ev_delete_ticket(id: String) -> Result<(), String> {
    ensure_db().await?;
    let pool = get_pool()?;

    sqlx::query("DELETE FROM ev_tickets WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn ev_search_tickets(query: String) -> Result<Vec<EvTicket>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let search_pattern = format!("%{}%", query);

    let rows = sqlx::query_as::<_, EvTicketRow>(
        "SELECT id, ticket_number, contact_name, contact_number, title, description,
                status, created_at, updated_at, closed_at
         FROM ev_tickets
         WHERE ticket_number LIKE ? OR contact_name LIKE ? OR title LIKE ? OR description LIKE ?
         ORDER BY created_at DESC"
    )
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .bind(&search_pattern)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_get_ticket_stats() -> Result<EvTicketStats, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let total_open: (i32,) = sqlx::query_as(
        "SELECT COUNT(*) FROM ev_tickets WHERE status = 'open'"
    )
    .fetch_one(&pool)
    .await
    .unwrap_or((0,));

    let total_closed: (i32,) = sqlx::query_as(
        "SELECT COUNT(*) FROM ev_tickets WHERE status = 'closed'"
    )
    .fetch_one(&pool)
    .await
    .unwrap_or((0,));

    let week_ago = (Utc::now() - Duration::days(7)).to_rfc3339();

    let closed_this_week: (i32,) = sqlx::query_as(
        "SELECT COUNT(*) FROM ev_tickets WHERE status = 'closed' AND closed_at >= ?"
    )
    .bind(&week_ago)
    .fetch_one(&pool)
    .await
    .unwrap_or((0,));

    let created_this_week: (i32,) = sqlx::query_as(
        "SELECT COUNT(*) FROM ev_tickets WHERE created_at >= ?"
    )
    .bind(&week_ago)
    .fetch_one(&pool)
    .await
    .unwrap_or((0,));

    Ok(EvTicketStats {
        total_open: total_open.0,
        total_closed: total_closed.0,
        closed_this_week: closed_this_week.0,
        created_this_week: created_this_week.0,
    })
}

// ══════════════════════════════════════════════════════════════════════════════
// Ticket Updates Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub async fn ev_get_ticket_updates(ticket_id: String) -> Result<Vec<EvTicketUpdate>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let rows = sqlx::query_as::<_, EvTicketUpdateRow>(
        "SELECT id, ticket_id, content, created_at
         FROM ev_ticket_updates
         WHERE ticket_id = ?
         ORDER BY created_at ASC"
    )
    .bind(&ticket_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_create_ticket_update(ticket_id: String, content: String) -> Result<EvTicketUpdate, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    sqlx::query(
        "INSERT INTO ev_ticket_updates (id, ticket_id, content, created_at)
         VALUES (?, ?, ?, ?)"
    )
    .bind(&id)
    .bind(&ticket_id)
    .bind(&content)
    .bind(&now_str)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    // Also update the ticket's updated_at timestamp
    sqlx::query("UPDATE ev_tickets SET updated_at = ? WHERE id = ?")
        .bind(&now_str)
        .bind(&ticket_id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(EvTicketUpdate {
        id,
        ticket_id,
        content,
        created_at: now,
    })
}

#[tauri::command]
pub async fn ev_delete_ticket_update(id: String) -> Result<(), String> {
    ensure_db().await?;
    let pool = get_pool()?;

    sqlx::query("DELETE FROM ev_ticket_updates WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// Attachment Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub async fn ev_get_ticket_attachments(ticket_id: String) -> Result<Vec<EvAttachment>, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let rows = sqlx::query_as::<_, EvAttachmentRow>(
        "SELECT id, ticket_id, filename, mime_type, file_path, size, created_at
         FROM ev_attachments
         WHERE ticket_id = ?
         ORDER BY created_at ASC"
    )
    .bind(&ticket_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

#[tauri::command]
pub async fn ev_add_attachment(
    ticket_id: String,
    filename: String,
    mime_type: String,
    data: String, // Base64 encoded file data
) -> Result<EvAttachment, String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    // Create attachment directory structure
    let attachments_dir = get_ev_attachments_dir();
    let ticket_dir = attachments_dir.join(&ticket_id);
    fs::create_dir_all(&ticket_dir).map_err(|e| e.to_string())?;

    // Generate unique filename to avoid conflicts
    let file_ext = PathBuf::from(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e))
        .unwrap_or_default();
    let unique_filename = format!("{}{}", id, file_ext);
    let file_path = ticket_dir.join(&unique_filename);

    // Decode and save file
    let file_data = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        &data,
    )
    .map_err(|e| e.to_string())?;

    let file_size = file_data.len() as i64;
    fs::write(&file_path, &file_data).map_err(|e| e.to_string())?;

    let file_path_str = file_path.to_string_lossy().to_string();

    sqlx::query(
        "INSERT INTO ev_attachments (id, ticket_id, filename, mime_type, file_path, size, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&id)
    .bind(&ticket_id)
    .bind(&filename)
    .bind(&mime_type)
    .bind(&file_path_str)
    .bind(&file_size)
    .bind(&now_str)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    // Update ticket's updated_at timestamp
    sqlx::query("UPDATE ev_tickets SET updated_at = ? WHERE id = ?")
        .bind(&now_str)
        .bind(&ticket_id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(EvAttachment {
        id,
        ticket_id,
        filename,
        mime_type,
        file_path: file_path_str,
        size: file_size,
        created_at: now,
    })
}

#[tauri::command]
pub async fn ev_delete_attachment(id: String) -> Result<(), String> {
    ensure_db().await?;
    let pool = get_pool()?;

    // Get file path before deleting record
    let file_path: Option<(String,)> = sqlx::query_as(
        "SELECT file_path FROM ev_attachments WHERE id = ?"
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| e.to_string())?;

    // Delete database record
    sqlx::query("DELETE FROM ev_attachments WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;

    // Delete file if exists
    if let Some((path,)) = file_path {
        fs::remove_file(&path).ok();
    }

    Ok(())
}

#[tauri::command]
pub async fn ev_open_attachment(id: String) -> Result<(), String> {
    ensure_db().await?;
    let pool = get_pool()?;

    let file_path: (String,) = sqlx::query_as(
        "SELECT file_path FROM ev_attachments WHERE id = ?"
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .map_err(|e| format!("Attachment not found: {}", e))?;

    // Check if file exists
    if !std::path::Path::new(&file_path.0).exists() {
        return Err("File not found on disk".to_string());
    }

    // Open with system default application
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &file_path.0])
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&file_path.0)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&file_path.0)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// Helper Row Types for SQLx
// ══════════════════════════════════════════════════════════════════════════════

#[derive(sqlx::FromRow)]
struct EvTicketRow {
    id: String,
    ticket_number: String,
    contact_name: String,
    contact_number: String,
    title: String,
    description: String,
    status: String,
    created_at: String,
    updated_at: String,
    closed_at: Option<String>,
}

impl From<EvTicketRow> for EvTicket {
    fn from(row: EvTicketRow) -> Self {
        EvTicket {
            id: row.id,
            ticket_number: row.ticket_number,
            contact_name: row.contact_name,
            contact_number: row.contact_number,
            title: row.title,
            description: row.description,
            status: EvTicketStatus::from_str(&row.status),
            created_at: row.created_at.parse().unwrap_or_else(|_| Utc::now()),
            updated_at: row.updated_at.parse().unwrap_or_else(|_| Utc::now()),
            closed_at: row.closed_at.and_then(|s| s.parse().ok()),
        }
    }
}

#[derive(sqlx::FromRow)]
struct EvTicketUpdateRow {
    id: String,
    ticket_id: String,
    content: String,
    created_at: String,
}

impl From<EvTicketUpdateRow> for EvTicketUpdate {
    fn from(row: EvTicketUpdateRow) -> Self {
        EvTicketUpdate {
            id: row.id,
            ticket_id: row.ticket_id,
            content: row.content,
            created_at: row.created_at.parse().unwrap_or_else(|_| Utc::now()),
        }
    }
}

#[derive(sqlx::FromRow)]
struct EvAttachmentRow {
    id: String,
    ticket_id: String,
    filename: String,
    mime_type: String,
    file_path: String,
    size: i64,
    created_at: String,
}

impl From<EvAttachmentRow> for EvAttachment {
    fn from(row: EvAttachmentRow) -> Self {
        EvAttachment {
            id: row.id,
            ticket_id: row.ticket_id,
            filename: row.filename,
            mime_type: row.mime_type,
            file_path: row.file_path,
            size: row.size,
            created_at: row.created_at.parse().unwrap_or_else(|_| Utc::now()),
        }
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// Export Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub fn ev_open_file(path: String) -> Result<(), String> {
    // Check if file exists
    if !std::path::Path::new(&path).exists() {
        return Err("File not found".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path])
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub fn ev_open_exports_folder() -> Result<(), String> {
    let downloads_dir = dirs::download_dir().unwrap_or_else(|| PathBuf::from("."));

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&downloads_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&downloads_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&downloads_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn ev_export_to_pdf(ticket_id: String, output_path: String) -> Result<String, String> {
    ensure_db().await?;

    // Get ticket
    let ticket = ev_get_ticket_by_id(ticket_id.clone())
        .await?
        .ok_or_else(|| "Ticket not found".to_string())?;

    // Get updates
    let updates = ev_get_ticket_updates(ticket_id.clone()).await?;

    // Get attachments
    let attachments = ev_get_ticket_attachments(ticket_id).await?;

    // Generate PDF at user-specified path
    let output = PathBuf::from(&output_path);
    pdf_service::generate_pdf(&ticket, &updates, &attachments, &output)?;

    Ok(output_path)
}

#[tauri::command]
pub async fn ev_export_to_docx(ticket_id: String, output_path: String) -> Result<String, String> {
    ensure_db().await?;

    // Get ticket
    let ticket = ev_get_ticket_by_id(ticket_id.clone())
        .await?
        .ok_or_else(|| "Ticket not found".to_string())?;

    // Get updates
    let updates = ev_get_ticket_updates(ticket_id.clone()).await?;

    // Get attachments
    let attachments = ev_get_ticket_attachments(ticket_id).await?;

    // Generate DOCX at user-specified path
    let output = PathBuf::from(&output_path);
    docx_service::generate_docx(&ticket, &updates, &attachments, &output)?;

    Ok(output_path)
}

#[tauri::command]
pub async fn ev_export_all_to_pdf(output_path: String) -> Result<String, String> {
    ensure_db().await?;

    // Get all tickets
    let tickets = ev_get_all_tickets().await?;

    // Collect all ticket data
    let mut tickets_data: Vec<pdf_service::TicketData> = Vec::new();

    for ticket in tickets {
        let updates = ev_get_ticket_updates(ticket.id.clone()).await?;
        let attachments = ev_get_ticket_attachments(ticket.id.clone()).await?;

        tickets_data.push(pdf_service::TicketData {
            ticket,
            updates,
            attachments,
        });
    }

    // Generate the PDF report
    let output = PathBuf::from(&output_path);
    pdf_service::generate_all_tickets_pdf(&tickets_data, &output)?;

    Ok(output_path)
}

#[tauri::command]
pub async fn ev_export_all_to_docx(output_path: String) -> Result<String, String> {
    ensure_db().await?;

    // Get all tickets
    let tickets = ev_get_all_tickets().await?;

    // Collect all ticket data
    let mut tickets_data: Vec<docx_service::TicketData> = Vec::new();

    for ticket in tickets {
        let updates = ev_get_ticket_updates(ticket.id.clone()).await?;
        let attachments = ev_get_ticket_attachments(ticket.id.clone()).await?;

        tickets_data.push(docx_service::TicketData {
            ticket,
            updates,
            attachments,
        });
    }

    // Generate the DOCX report
    let output = PathBuf::from(&output_path);
    docx_service::generate_all_tickets_docx(&tickets_data, &output)?;

    Ok(output_path)
}

