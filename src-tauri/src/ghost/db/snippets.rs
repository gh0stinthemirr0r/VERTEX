//! GHOST Command Snippets
//!
//! Reusable command snippets for SSH sessions.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::GhostDatabase;

/// Command snippet
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct GhostSnippet {
    pub id: String,
    pub name: String,
    pub command: String,
    pub description: Option<String>,
    pub tags: Option<String>,
    pub created_at: String,
}

/// Input for creating/updating a snippet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostSnippetInput {
    pub id: Option<String>,
    pub name: String,
    pub command: String,
    pub description: Option<String>,
    pub tags: Option<Vec<String>>,
}

impl GhostDatabase {
    /// Get all snippets
    pub async fn get_ghost_snippets(&self) -> Result<Vec<GhostSnippet>, sqlx::Error> {
        sqlx::query_as::<_, GhostSnippet>("SELECT * FROM ghost_snippets ORDER BY name ASC")
            .fetch_all(self.pool())
            .await
    }

    /// Get a single snippet by ID
    pub async fn get_ghost_snippet(&self, id: &str) -> Result<Option<GhostSnippet>, sqlx::Error> {
        sqlx::query_as::<_, GhostSnippet>("SELECT * FROM ghost_snippets WHERE id = ?")
            .bind(id)
            .fetch_optional(self.pool())
            .await
    }

    /// Save a snippet (insert or update)
    pub async fn save_ghost_snippet(&self, input: GhostSnippetInput) -> Result<GhostSnippet, sqlx::Error> {
        let id = input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let now = Utc::now().to_rfc3339();
        let tags_json = input
            .tags
            .map(|tags| serde_json::to_string(&tags).unwrap_or_default());

        sqlx::query(
            r#"
            INSERT INTO ghost_snippets (id, name, command, description, tags, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                command = excluded.command,
                description = excluded.description,
                tags = excluded.tags
            "#,
        )
        .bind(&id)
        .bind(&input.name)
        .bind(&input.command)
        .bind(&input.description)
        .bind(&tags_json)
        .bind(&now)
        .execute(self.pool())
        .await?;

        self.get_ghost_snippet(&id)
            .await?
            .ok_or_else(|| sqlx::Error::RowNotFound)
    }

    /// Delete a snippet
    pub async fn delete_ghost_snippet(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM ghost_snippets WHERE id = ?")
            .bind(id)
            .execute(self.pool())
            .await?;
        Ok(())
    }

    /// Search snippets by name or tags
    pub async fn search_ghost_snippets(&self, query: &str) -> Result<Vec<GhostSnippet>, sqlx::Error> {
        let search_pattern = format!("%{}%", query);

        sqlx::query_as::<_, GhostSnippet>(
            r#"
            SELECT * FROM ghost_snippets
            WHERE name LIKE ? OR description LIKE ? OR tags LIKE ?
            ORDER BY name ASC
            "#,
        )
        .bind(&search_pattern)
        .bind(&search_pattern)
        .bind(&search_pattern)
        .fetch_all(self.pool())
        .await
    }
}
