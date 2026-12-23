use keyring::Entry;
use rusqlite::{params, Connection, Result};
use serde::Serialize;
use std::fmt::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

#[derive(Serialize)]
pub struct ClipItem {
    pub id: i64,
    #[serde(rename = "type")]
    pub item_type: String,
    pub content: Option<String>,
    pub timestamp: i64,
    pub pinned: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Serialize)]
pub struct HistorySnapshot {
    revision: u64,
    items: Vec<ClipItem>,
}

pub struct History {
    db: Connection,
    pub persistent: bool,
}

impl History {
    pub fn open(dir: Option<&Path>, entry: Option<&Entry>) -> Result<Self> {
        if let (Some(dir), Some(entry)) = (dir, entry) {
            if let Ok(history) = Self::encrypted(dir, entry) {
                return Ok(history);
            }
        }

        eprintln!("Encrypted history unavailable. Using memory only for this session.");
        Self::initialize(Connection::open_in_memory()?, false)
    }

    fn encrypted(
        dir: &Path,
        entry: &Entry,
    ) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join("history.sqlite3");
        let key = match entry.get_secret() {
            Ok(bytes) => Zeroizing::new(bytes),
            // Never replace a missing key for an existing database.
            Err(keyring::Error::NoEntry) if !path.try_exists()? => {
                let mut bytes = Zeroizing::new(vec![0; 32]);
                getrandom::fill(&mut bytes).map_err(|_| "Could not generate key")?;
                entry.set_secret(&bytes)?;
                let saved = Zeroizing::new(entry.get_secret()?);
                if saved != bytes {
                    return Err("Keyring verification failed".into());
                }
                saved
            }
            Err(err) => return Err(err.into()),
        };
        if key.len() != 32 {
            return Err("Invalid history key".into());
        }

        // SQLCipher raw keys use a quoted 64-character hexadecimal blob.
        let mut raw = Zeroizing::new(String::with_capacity(67));
        raw.push_str("x'");
        for byte in key.iter() {
            write!(raw, "{byte:02x}")?;
        }
        raw.push('\'');
        let db = Connection::open(path)?;
        db.pragma_update(None, "key", raw.as_str())?;
        // SQLite silently ignores unknown pragmas. Require positive confirmation
        // before any schema or clipboard writes, and read a page to verify the key.
        let status: String = db.query_row("PRAGMA cipher_status", [], |row| row.get(0))?;
        if status != "1" {
            return Err("SQLCipher is inactive".into());
        }
        db.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
        Ok(Self::initialize(db, true)?)
    }

    fn initialize(db: Connection, persistent: bool) -> Result<Self> {
        db.execute_batch(
            "PRAGMA temp_store = MEMORY;
             PRAGMA secure_delete = ON;
             CREATE TABLE IF NOT EXISTS clips (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 content TEXT,
                 image BLOB,
                 width INTEGER,
                 height INTEGER,
                 timestamp INTEGER NOT NULL,
                 pinned INTEGER NOT NULL DEFAULT 0,
                 CHECK ((content IS NULL) != (image IS NULL))
             );",
        )?;
        Ok(Self { db, persistent })
    }

    pub fn items_since(&self, last_revision: Option<u64>) -> Result<Option<HistorySnapshot>> {
        // All popups share this connection, so its change count covers copies,
        // pinning, deletion and clearing for the lifetime of the app.
        let revision = self.db.total_changes();
        if last_revision == Some(revision) {
            return Ok(None);
        }
        Ok(Some(HistorySnapshot {
            revision,
            items: self.items()?,
        }))
    }

    fn items(&self) -> Result<Vec<ClipItem>> {
        let mut statement = self.db.prepare(
            "SELECT id, content, timestamp, pinned, width, height
             FROM clips ORDER BY pinned DESC, timestamp DESC, id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let content: Option<String> = row.get(1)?;
            Ok(ClipItem {
                id: row.get(0)?,
                item_type: if content.is_some() { "text" } else { "image" }.into(),
                content,
                timestamp: row.get(2)?,
                pinned: row.get(3)?,
                width: row.get(4)?,
                height: row.get(5)?,
            })
        })?;
        rows.collect()
    }

    pub fn save_text(&mut self, text: &str) -> Result<()> {
        self.save(Some(text), None, None, None)
    }

    pub fn save_image(&mut self, png: &[u8], width: u32, height: u32) -> Result<()> {
        self.save(None, Some(png), Some(width), Some(height))
    }

    fn save(
        &mut self,
        text: Option<&str>,
        png: Option<&[u8]>,
        width: Option<u32>,
        height: Option<u32>,
    ) -> Result<()> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        let tx = self.db.transaction()?;
        // Refresh repeated text without losing its pin. Images are never deduplicated here.
        if text.is_none()
            || tx.execute(
                "UPDATE clips SET timestamp = ?1 WHERE content = ?2",
                params![timestamp, text],
            )? == 0
        {
            tx.execute(
                "INSERT INTO clips (content, image, width, height, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![text, png, width, height, timestamp],
            )?;
        }
        tx.execute(
            "DELETE FROM clips WHERE pinned = 0 AND id IN (
                 SELECT id FROM clips ORDER BY pinned DESC, timestamp DESC, id DESC LIMIT -1 OFFSET 100
             )",
            [],
        )?;
        tx.commit()
    }

    pub fn text(&self, id: i64) -> Result<Option<String>> {
        self.db
            .query_row("SELECT content FROM clips WHERE id = ?1", [id], |row| {
                row.get(0)
            })
    }

    pub fn image(&self, id: i64) -> Result<Vec<u8>> {
        self.db
            .query_row("SELECT image FROM clips WHERE id = ?1", [id], |row| {
                row.get(0)
            })
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.db.execute("DELETE FROM clips WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn toggle_pin(&self, id: i64) -> Result<()> {
        self.db
            .execute("UPDATE clips SET pinned = NOT pinned WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn clear_unpinned(&self) -> Result<()> {
        self.db.execute("DELETE FROM clips WHERE pinned = 0", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keyring::mock::MockCredential;
    use std::fs;

    #[test]
    fn popups_only_fetch_changes_since_their_last_snapshot() {
        let mut history = History::open(None, None).unwrap();
        let initial = history.items_since(None).unwrap().unwrap();
        assert!(initial.items.is_empty());
        let hidden = Some(initial.revision);

        history.save_text("keep").unwrap();
        let visible = history.items_since(hidden).unwrap().unwrap();
        let id = visible.items[0].id;
        history.toggle_pin(id).unwrap();
        history.save_text("temporary").unwrap();
        history.clear_unpinned().unwrap();

        let reopened = history.items_since(hidden).unwrap().unwrap();
        assert_eq!(reopened.items.len(), 1);
        assert!(reopened.items[0].pinned);
        assert_ne!(visible.revision, reopened.revision);
        assert!(history
            .items_since(Some(reopened.revision))
            .unwrap()
            .is_none());
    }

    #[test]
    fn encrypted_history_reopens_only_with_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let entry = Entry::new_with_credential(Box::<MockCredential>::default());
        let open = |key| History::open(Some(dir.path()), Some(key)).unwrap();
        let mut history = open(&entry);
        assert!(history.persistent);
        let text = "sample text that must never appear on disk";
        history.save_text(text).unwrap();
        let png = crate::encode_png(1, 1, &[10, 20, 30, 255]).unwrap();
        history.save_image(&png, 1, 1).unwrap();
        drop(history);

        let file = dir.path().join("history.sqlite3");
        let bytes = fs::read(&file).unwrap();
        assert!(!bytes.starts_with(b"SQLite format 3"));
        assert!(!bytes.windows(text.len()).any(|w| w == text.as_bytes()));
        assert!(!bytes.windows(8).any(|w| w == &png[..8]));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);

        let other = Entry::new_with_credential(Box::<MockCredential>::default());
        assert!(!open(&other).persistent);
        assert!(matches!(other.get_secret(), Err(keyring::Error::NoEntry)));
        other.set_secret(&[9; 32]).unwrap();
        let mut fallback = open(&other);
        assert!(!fallback.persistent);
        fallback.save_text("session only").unwrap();
        assert_eq!(fs::read(file).unwrap(), bytes);

        let reopened = open(&entry);
        let items = reopened.items().unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(reopened.image(items[0].id).unwrap(), png);
        assert_eq!(reopened.text(items[1].id).unwrap().as_deref(), Some(text));
    }

    #[test]
    fn unavailable_keyring_keeps_history_in_memory_and_preserves_pins() {
        let dir = tempfile::tempdir().unwrap();
        let mut history = History::open(Some(dir.path()), None).unwrap();
        assert!(!history.persistent);
        history.save_text("keep").unwrap();
        let id = history.items().unwrap()[0].id;
        history.toggle_pin(id).unwrap();
        history.save_text("keep").unwrap();
        assert_eq!(history.items().unwrap().len(), 1);
        for n in 0..105 {
            history.save_text(&n.to_string()).unwrap();
        }
        let items = history.items().unwrap();
        assert_eq!(items.len(), 100);
        assert!(items[0].pinned);
        assert_eq!(items[1].content.as_deref(), Some("104"));
        history.clear_unpinned().unwrap();
        assert_eq!(history.items().unwrap().len(), 1);
        history.delete(id).unwrap();
        assert!(history.items().unwrap().is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
