use rusqlite::{Connection, params};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClipItem {
    pub id: i64,
    pub content_type: i64,
    pub plain_text: Option<String>,
    pub rich_text: Option<String>,
    pub image_path: Option<String>,
    pub thumb_path: Option<String>,
    pub content_hash: String,
    pub is_pinned: bool,
    pub created_at: String,
    pub note: String,
    pub keep_forever: bool,
}

pub struct Database {
    pub conn: Mutex<Connection>,
    pub images_dir: PathBuf,
}

impl Database {
    pub fn new(app_data: &PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(app_data).map_err(|e| e.to_string())?;

        let images_dir = app_data.join("images");
        std::fs::create_dir_all(&images_dir).map_err(|e| e.to_string())?;

        let db_path = app_data.join("clipboard.db");
        let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;

        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=OFF;")
            .map_err(|e| e.to_string())?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clipboard_items (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                content_type INTEGER NOT NULL,
                plain_text  TEXT,
                rich_text   TEXT,
                image_path  TEXT,
                thumb_path  TEXT,
                content_hash TEXT NOT NULL,
                is_pinned   INTEGER DEFAULT 0,
                created_at  TEXT NOT NULL
            );"
        ).map_err(|e| e.to_string())?;

        // Try FTS5, fall back silently if unavailable
        let _ = conn.execute_batch(
            "CREATE VIRTUAL TABLE IF NOT EXISTS clipboard_fts USING fts5(
                plain_text,
                content='clipboard_items',
                content_rowid='id'
            );"
        );

        // Migrations: add columns that may not exist yet
        Self::migrate(&conn).map_err(|e| e.to_string())?;

        Ok(Self {
            conn: Mutex::new(conn),
            images_dir,
        })
    }

    fn migrate(conn: &Connection) -> Result<(), String> {
        // Add note column (v0.1 → v0.2)
        let has_note: bool = conn
            .prepare("SELECT COUNT(*) FROM pragma_table_info('clipboard_items') WHERE name='note'")
            .map_err(|e| e.to_string())?
            .query_row([], |row| row.get::<_, i64>(0))
            .map(|c| c > 0)
            .unwrap_or(false);

        if !has_note {
            conn.execute("ALTER TABLE clipboard_items ADD COLUMN note TEXT DEFAULT ''", [])
                .map_err(|e| e.to_string())?;
        }

        // Add keep_forever column
        let has_kf: bool = conn
            .prepare("SELECT COUNT(*) FROM pragma_table_info('clipboard_items') WHERE name='keep_forever'")
            .map_err(|e| e.to_string())?
            .query_row([], |row| row.get::<_, i64>(0))
            .map(|c| c > 0)
            .unwrap_or(false);

        if !has_kf {
            conn.execute("ALTER TABLE clipboard_items ADD COLUMN keep_forever INTEGER DEFAULT 0", [])
                .map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    pub fn insert(
        &self,
        content: &super::formats::ClipContent,
        content_type: i64,
        content_hash: &str,
        created_at: &str,
    ) -> Result<i64, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        conn.execute(
            "INSERT INTO clipboard_items
                (content_type, plain_text, rich_text, image_path, thumb_path, content_hash, is_pinned, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)",
            params![
                content_type,
                content.plain_text,
                content.rich_text,
                content.image_path,
                content.thumb_path,
                content_hash,
                created_at,
            ],
        ).map_err(|e| e.to_string())?;

        Ok(conn.last_insert_rowid())
    }

    pub fn get_items(&self, search: Option<&str>) -> Result<Vec<ClipItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let has_fts: bool = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='clipboard_fts'")
            .map_err(|e| e.to_string())?
            .exists([])
            .map_err(|e| e.to_string())?;

        let (sql, params_vec): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = match search {
            Some(query) if !query.trim().is_empty() && has_fts => {
                let safe = query.trim().replace('"', "");
                (format!(
                    "SELECT id, content_type, plain_text, rich_text, image_path, thumb_path,
                            content_hash, is_pinned, created_at,
                            COALESCE(note, '') as note, COALESCE(keep_forever, 0) as keep_forever
                     FROM clipboard_items ci
                     INNER JOIN clipboard_fts fts ON ci.id = fts.rowid
                     WHERE clipboard_fts MATCH '\"{}\"'
                     ORDER BY ci.is_pinned DESC, ci.created_at DESC
                     LIMIT 500",
                    safe
                ), vec![])
            }
            Some(query) if !query.trim().is_empty() => {
                let like = format!("%{}%", query.trim().replace('%', "").replace('_', ""));
                (format!(
                    "SELECT id, content_type, plain_text, rich_text, image_path, thumb_path,
                            content_hash, is_pinned, created_at,
                            COALESCE(note, '') as note, COALESCE(keep_forever, 0) as keep_forever
                     FROM clipboard_items
                     WHERE plain_text LIKE ?1
                     ORDER BY is_pinned DESC, created_at DESC
                     LIMIT 500"
                ), vec![Box::new(like) as Box<dyn rusqlite::types::ToSql>])
            }
            _ => (
                "SELECT id, content_type, plain_text, rich_text, image_path, thumb_path,
                        content_hash, is_pinned, created_at,
                        COALESCE(note, '') as note, COALESCE(keep_forever, 0) as keep_forever
                 FROM clipboard_items
                 ORDER BY is_pinned DESC, created_at DESC
                 LIMIT 500".to_string(),
                vec![],
            ),
        };

        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

        let params_refs: Vec<&dyn rusqlite::types::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();

        let items = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(ClipItem {
                id: row.get(0)?,
                content_type: row.get(1)?,
                plain_text: row.get(2)?,
                rich_text: row.get(3)?,
                image_path: row.get(4)?,
                thumb_path: row.get(5)?,
                content_hash: row.get(6)?,
                is_pinned: row.get(7)?,
                created_at: row.get(8)?,
                note: row.get(9)?,
                keep_forever: row.get(10)?,
            })
        }).map_err(|e| e.to_string())?;

        items.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_last_hash(&self) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        match conn.query_row(
            "SELECT content_hash FROM clipboard_items ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        ) {
            Ok(hash) => Ok(Some(hash)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn toggle_pin(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "UPDATE clipboard_items SET is_pinned = 1 - is_pinned WHERE id = ?1
             RETURNING is_pinned",
            params![id],
            |row| row.get(0),
        ).map_err(|e| e.to_string())
    }

    pub fn update_note(&self, id: i64, note: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE clipboard_items SET note = ?1 WHERE id = ?2",
            params![note, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn toggle_keep_forever(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "UPDATE clipboard_items SET keep_forever = 1 - COALESCE(keep_forever, 0) WHERE id = ?1
             RETURNING COALESCE(keep_forever, 0)",
            params![id],
            |row| row.get::<_, bool>(0),
        ).map_err(|e| e.to_string())
    }

    pub fn delete_item(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let (img, thumb): (Option<String>, Option<String>) = conn.query_row(
            "SELECT image_path, thumb_path FROM clipboard_items WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap_or((None, None));

        conn.execute("DELETE FROM clipboard_items WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;

        if let Some(p) = img { let _ = std::fs::remove_file(&p); }
        if let Some(p) = thumb { let _ = std::fs::remove_file(&p); }

        Ok(())
    }

    pub fn cleanup_expired(&self, retention_days: i64) -> Result<u64, String> {
        if retention_days <= 0 {
            return Ok(0);
        }
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let mut stmt = conn.prepare(
            "SELECT image_path, thumb_path FROM clipboard_items
             WHERE is_pinned = 0 AND COALESCE(keep_forever, 0) = 0
             AND created_at < datetime('now', ?1)"
        ).map_err(|e| e.to_string())?;

        let rows: Vec<(Option<String>, Option<String>)> = stmt.query_map(
            params![format!("-{} days", retention_days)],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

        drop(stmt);

        let deleted = conn.execute(
            "DELETE FROM clipboard_items
             WHERE is_pinned = 0 AND COALESCE(keep_forever, 0) = 0
             AND created_at < datetime('now', ?1)",
            params![format!("-{} days", retention_days)],
        ).map_err(|e| e.to_string())?;

        for (img, thumb) in rows {
            if let Some(p) = img { let _ = std::fs::remove_file(&p); }
            if let Some(p) = thumb { let _ = std::fs::remove_file(&p); }
        }

        Ok(deleted as u64)
    }
}
