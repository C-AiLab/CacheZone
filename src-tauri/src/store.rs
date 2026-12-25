// store.rs
// SQLite 索引 + 文件落盘 + LRU 淘汰 + zip 打包

use crate::config::Config;
use chrono::Utc;
use rusqlite::Connection;
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: String, // file / text / image / video
    pub path: String,
    pub size: u64,
    pub source_app: String,
    pub created_at: i64,
    pub last_used_at: i64,
}

pub struct Store {
    conn: Mutex<Connection>,
    items_dir: PathBuf,
    max_bytes: u64,
    evict_ratio: f64,
    auto_clear_days: u32,
    zip_prefix: String,
}

impl Store {
    pub fn new(cfg: &Config) -> std::io::Result<Self> {
        let storage = cfg.storage_dir();
        fs::create_dir_all(&storage)?;
        let items_dir = cfg.items_dir();
        fs::create_dir_all(&items_dir)?;

        let conn = Connection::open(cfg.db_path()).expect("open sqlite");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS items (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                path TEXT NOT NULL,
                size INTEGER NOT NULL,
                source_app TEXT DEFAULT '',
                created_at INTEGER NOT NULL,
                last_used_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_last_used ON items(last_used_at DESC);
            CREATE INDEX IF NOT EXISTS idx_created   ON items(created_at DESC);",
        )
        .ok();

        let store = Self {
            conn: Mutex::new(conn),
            items_dir,
            max_bytes: cfg.max_total_size_mb * 1024 * 1024,
            evict_ratio: cfg.lru_evict_percent,
            auto_clear_days: cfg.auto_clear_days,
            zip_prefix: cfg.zip_prefix.clone(),
        };
        store.run_auto_clear();
        Ok(store)
    }

    fn detect_kind(name: &str) -> &'static str {
        let ext = Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tiff" => "image",
            "mp4" | "mov" | "avi" | "mkv" | "webm" | "flv" => "video",
            _ => "file",
        }
    }

    pub fn add_file(&self, src: &Path, source_app: &str) -> Option<Item> {
        if !src.exists() {
            return None;
        }
        let id = Uuid::new_v4().simple().to_string()[..12].to_string();
        let original_name = src
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unnamed")
            .to_string();
        let ext = src
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_default();
        let stored_name = format!("{}{}", id, ext);
        let dst = self.items_dir.join(&stored_name);

        if fs::copy(src, &dst).is_err() {
            return None;
        }
        let size = fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
        let kind = Self::detect_kind(&original_name).to_string();
        let now = Utc::now().timestamp();

        let conn = self.conn.lock().ok()?;
        conn.execute(
            "INSERT INTO items (id, name, kind, path, size, source_app, created_at, last_used_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                id, original_name, kind,
                dst.to_string_lossy(), size, source_app, now, now
            ],
        )
        .ok()?;
        drop(conn);
        self.evict_if_needed();
        self.get_item(&id)
    }

    pub fn add_text(&self, text: &str, source_app: &str) -> Option<Item> {
        if text.is_empty() {
            return None;
        }
        let id = Uuid::new_v4().simple().to_string()[..12].to_string();
        let stored_name = format!("{}.txt", id);
        let dst = self.items_dir.join(&stored_name);
        let mut f = fs::File::create(&dst).ok()?;
        f.write_all(text.as_bytes()).ok()?;
        let size = text.len() as u64;
        let preview: String = text.trim().lines().next().unwrap_or("").chars().take(40).collect();
        let name = if preview.is_empty() { "文本片段".to_string() } else { preview };
        let now = Utc::now().timestamp();
        let conn = self.conn.lock().ok()?;
        conn.execute(
            "INSERT INTO items (id, name, kind, path, size, source_app, created_at, last_used_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                id, name, "text",
                dst.to_string_lossy(), size, source_app, now, now
            ],
        )
        .ok()?;
        drop(conn);
        self.evict_if_needed();
        self.get_item(&id)
    }

    pub fn list_recent(&self, limit: u32) -> Vec<Item> {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return vec![],
        };
        let mut stmt = match conn.prepare(
            "SELECT id, name, kind, path, size, source_app, created_at, last_used_at \
             FROM items ORDER BY last_used_at DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        let rows = match stmt
            .query_map(rusqlite::params![limit as i64], |row| {
                Ok(Item {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    path: row.get(3)?,
                    size: row.get(4)?,
                    source_app: row.get(5).unwrap_or_default(),
                    created_at: row.get(6)?,
                    last_used_at: row.get(7)?,
                })
            }) {
            Ok(r) => r,
            Err(_) => return vec![],
        };
        rows.filter_map(|r| r.ok()).collect()
    }

    pub fn get_item(&self, id: &str) -> Option<Item> {
        let conn = self.conn.lock().ok()?;
        conn.query_row(
            "SELECT id, name, kind, path, size, source_app, created_at, last_used_at \
             FROM items WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(Item {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    path: row.get(3)?,
                    size: row.get(4)?,
                    source_app: row.get(5).unwrap_or_default(),
                    created_at: row.get(6)?,
                    last_used_at: row.get(7)?,
                })
            },
        )
        .ok()
    }

    pub fn touch(&self, id: &str) {
        if let Ok(conn) = self.conn.lock() {
            let now = Utc::now().timestamp();
            let _ = conn.execute(
                "UPDATE items SET last_used_at = ?1 WHERE id = ?2",
                rusqlite::params![now, id],
            );
        }
    }

    pub fn delete(&self, id: &str) {
        if let Some(item) = self.get_item(id) {
            let _ = fs::remove_file(&item.path);
        }
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute("DELETE FROM items WHERE id = ?1", rusqlite::params![id]);
        }
    }

    pub fn clear_all(&self) -> usize {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return 0,
        };
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
            .unwrap_or(0);
        // 删除所有文件
        if let Ok(mut stmt) = conn.prepare("SELECT path FROM items") {
            if let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) {
                for path in rows.flatten() {
                    let _ = fs::remove_file(&path);
                }
            }
        }
        let _ = conn.execute("DELETE FROM items", []);
        count as usize
    }

    pub fn total_size(&self) -> u64 {
        if let Ok(conn) = self.conn.lock() {
            if let Ok(v) =
                conn.query_row("SELECT COALESCE(SUM(size), 0) FROM items", [], |row| row.get(0))
            {
                return v;
            }
        }
        0
    }

    pub fn total_count(&self) -> u64 {
        if let Ok(conn) = self.conn.lock() {
            if let Ok(v) =
                conn.query_row("SELECT COUNT(*) FROM items", [], |row| row.get(0))
            {
                return v;
            }
        }
        0
    }

    fn run_auto_clear(&self) {
        if self.auto_clear_days == 0 {
            return;
        }
        let cutoff = Utc::now().timestamp() - (self.auto_clear_days as i64) * 86400;
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return,
        };
        // 先收集再删，避免 stmt 借用 conn 的同时 conn.execute
        let to_delete: Vec<(String, String)> = match conn.prepare(
            "SELECT id, path FROM items WHERE last_used_at < ?1",
        ) {
            Ok(mut stmt) => match stmt.query_map(rusqlite::params![cutoff], |row| {
                Ok::<(String, String), rusqlite::Error>((row.get(0)?, row.get(1)?))
            }) {
                Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
                Err(_) => return,
            },
            Err(_) => return,
        };
        for (id, path) in to_delete {
            let _ = fs::remove_file(&path);
            let _ = conn.execute("DELETE FROM items WHERE id = ?1", rusqlite::params![id]);
        }
    }

    fn evict_if_needed(&self) {
        if self.total_size() <= self.max_bytes {
            return;
        }
        let target = (self.max_bytes as f64 * self.evict_ratio) as u64;
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return,
        };
        let candidates: Vec<(String, String, u64)> = match conn.prepare(
            "SELECT id, path, size FROM items ORDER BY last_used_at ASC",
        ) {
            Ok(mut stmt) => match stmt.query_map([], |row| {
                Ok::<(String, String, u64), rusqlite::Error>((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                ))
            }) {
                Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
                Err(_) => return,
            },
            Err(_) => return,
        };
        let mut freed = 0u64;
        for (id, path, size) in candidates {
            if freed >= target {
                break;
            }
            let _ = fs::remove_file(&path);
            let _ = conn.execute("DELETE FROM items WHERE id = ?1", rusqlite::params![id]);
            freed += size;
        }
    }

    pub fn make_zip(&self, ids: &[String]) -> Option<PathBuf> {
        if ids.is_empty() {
            return None;
        }
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let zip_name = format!("{}{}.zip", self.zip_prefix, ts);
        let zip_path = self.items_dir.join(zip_name);
        let zf = std::fs::File::create(&zip_path).ok()?;
        let mut zip = zip::ZipWriter::new(zf);
        let opts =
            zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let mut used_names = std::collections::HashSet::new();
        for id in ids {
            let item = match self.get_item(id) {
                Some(i) => i,
                None => continue,
            };
            let mut arcname = item.name.clone();
            if used_names.contains(&arcname) {
                let path = Path::new(&item.name);
                let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
                let ext = path.extension().and_then(|s| s.to_str());
                let mut i = 1;
                loop {
                    let candidate = match ext {
                        Some(e) => format!("{}_{}.{}", stem, i, e),
                        None => format!("{}_{}", stem, i),
                    };
                    if !used_names.contains(&candidate) {
                        arcname = candidate;
                        break;
                    }
                    i += 1;
                }
            }
            used_names.insert(arcname.clone());
            if let Ok(mut f) = std::fs::File::open(&item.path) {
                if zip.start_file(&arcname, opts).is_ok() {
                    let _ = std::io::copy(&mut f, &mut zip);
                }
            }
        }
        zip.finish().ok()?;
        Some(zip_path)
    }
}
