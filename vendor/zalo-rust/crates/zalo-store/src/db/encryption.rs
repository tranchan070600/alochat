//! Optional SQLCipher storage. Existing plaintext profiles are never migrated implicitly.
use super::*;
use std::io::{Read, Write};
use zeroize::Zeroizing;

const KEY_ENTROPY: &[u8] = b"AloChatDatabaseKeyV1";

fn key_path(path: &Path) -> PathBuf {
    path.with_extension("db.key")
}
fn pending_path(path: &Path) -> PathBuf {
    path.with_extension("db.pending")
}

pub(super) fn requires_key(path: &Path) -> Result<bool> {
    if pending_path(path).exists() {
        return Err(StoreError::Crypto(
            "Encrypted copy is incomplete; use the preserved source and create a new copy".into(),
        ));
    }
    if key_path(path).exists() && (!path.exists() || path.metadata()?.len() == 0) {
        return Err(StoreError::Crypto(
            "Encrypted data is missing; refusing to create an empty replacement".into(),
        ));
    }
    Ok(key_path(path).exists() || encrypted_header(path)?)
}
fn raw_key(key: &[u8]) -> Zeroizing<String> {
    Zeroizing::new(format!(
        "x'{}'",
        key.iter().map(|b| format!("{b:02x}")).collect::<String>()
    ))
}

fn read_key(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
    let protected = std::fs::read(key_path(path))?;
    let key = Zeroizing::new(crate::session::unprotect_bytes(&protected, KEY_ENTROPY)?);
    if key.len() != 32 {
        return Err(StoreError::Crypto("Invalid database key length".into()));
    }
    Ok(key)
}

fn write_new_key(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
    let mut key = Zeroizing::new(vec![0u8; 32]);
    rand::thread_rng().fill_bytes(&mut key);
    let protected = crate::session::protect_bytes(&key, KEY_ENTROPY)?;
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(key_path(path))?;
    file.write_all(&protected)?;
    file.sync_all()?;
    // Verify OS protection roundtrip before creating any encrypted content.
    if read_key(path)?.as_slice() != key.as_slice() {
        return Err(StoreError::Crypto(
            "Database key verification failed".into(),
        ));
    }
    Ok(key)
}

pub(super) fn encrypted_header(path: &Path) -> Result<bool> {
    if !path.exists() || path.metadata()?.len() == 0 {
        return Ok(false);
    }
    let mut file = std::fs::File::open(path)?;
    let mut header = [0u8; 16];
    let n = file.read(&mut header)?;
    Ok(n != 16 || &header != b"SQLite format 3\0")
}

fn keyed_connection(path: &Path, key: &[u8]) -> Result<Connection> {
    let conn = Connection::open(path)?;
    let value = raw_key(key);
    conn.pragma_update(None, "key", value.as_str())?;
    let version: String = conn.query_row("PRAGMA cipher_version", [], |r| r.get(0))?;
    if version.is_empty() {
        return Err(StoreError::Crypto("SQLCipher support unavailable".into()));
    }
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })?;
    Ok(conn)
}

impl ZaloDb {
    /// Exports an existing offline file without running AloChat schema migrations on it.
    /// READ_WRITE is needed by SQLite for the attached destination, but this method
    /// issues no writes or initialization against the source database.
    pub fn export_sqlcipher_file_copy(
        source: impl AsRef<Path>,
        destination: impl AsRef<Path>,
    ) -> Result<()> {
        let source = source.as_ref();
        if !source.is_file() {
            return Err(StoreError::InvalidInput(
                "Source database does not exist".into(),
            ));
        }
        let needs_key = requires_key(source)?;
        let conn =
            Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        if needs_key {
            let key = read_key(source)?;
            conn.pragma_update(None, "key", raw_key(&key).as_str())?;
        }
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
            r.get::<_, i64>(0)
        })?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.export_sqlcipher_copy(destination)
    }

    /// Reopens an explicitly encrypted profile. Missing/wrong keys fail without recreating data.
    pub(super) fn open_protected(path: &Path) -> Result<Self> {
        let key = read_key(path)?;
        Self::configure_and_init(keyed_connection(path, &key)?)
    }

    /// Creates a separate encrypted profile snapshot. Never overwrites source or destination.
    /// Caller must keep the returned .db and its OS-protected .db.key together.
    pub fn export_sqlcipher_copy(&self, destination: impl AsRef<Path>) -> Result<()> {
        let destination = destination.as_ref();
        ensure_parent_dir(destination)?;
        if destination.exists()
            || key_path(destination).exists()
            || pending_path(destination).exists()
        {
            return Err(StoreError::Io(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "Encrypted destination already exists",
            )));
        }
        let mut pending = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(pending_path(destination))?;
        pending.write_all(b"AloChat SQLCipher copy in progress; original preserved\n")?;
        pending.sync_all()?;
        drop(pending);
        let key = write_new_key(destination)?;
        // Reserve the exact destination before ATTACH; no existing user file is replaced.
        let output = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(destination)?;
        output.sync_all()?;
        drop(output);
        let conn = self.lock()?;
        let key_text = raw_key(&key);
        conn.execute(
            "ATTACH DATABASE ?1 AS alochat_encrypted KEY ?2",
            params![destination.to_string_lossy(), key_text.as_str()],
        )?;
        let exported: Result<()> = (|| {
            conn.query_row("SELECT sqlcipher_export('alochat_encrypted')", [], |_| {
                Ok(())
            })?;
            // SQLCipher export copies tables and indexes but not these header fields.
            let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
            let application: i64 = conn.pragma_query_value(None, "application_id", |r| r.get(0))?;
            conn.execute_batch(&format!(
                "PRAGMA alochat_encrypted.user_version={version}; PRAGMA alochat_encrypted.application_id={application};"
            ))?;
            Ok(())
        })();
        let detached = conn.execute_batch("DETACH DATABASE alochat_encrypted");
        exported?;
        detached?;
        drop(conn);
        let check = keyed_connection(destination, &key)?;
        let integrity: String = check.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if integrity != "ok" {
            return Err(StoreError::Crypto(
                "Encrypted copy integrity check failed; source preserved".into(),
            ));
        }
        let errors: Vec<String> = {
            let mut stmt = check.prepare("PRAGMA cipher_integrity_check")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            collect_rows(rows)?
        };
        if !errors.is_empty() {
            return Err(StoreError::Crypto(
                "Encrypted copy authentication failed; source preserved".into(),
            ));
        }
        drop(check);
        std::fs::OpenOptions::new()
            .write(true)
            .open(destination)?
            .sync_all()?;
        std::fs::remove_file(pending_path(destination))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sqlcipher_file_copy_does_not_initialize_or_migrate_the_source() {
        let root =
            std::env::temp_dir().join(format!("alochat-cipher-offline-{}", rand::random::<u64>()));
        std::fs::create_dir(&root).unwrap();
        let source = root.join("legacy.db");
        let target = root.join("encrypted.db");
        let conn = Connection::open(&source).unwrap();
        conn.execute_batch("CREATE TABLE legacy_data(value TEXT); INSERT INTO legacy_data VALUES ('preserve'); PRAGMA user_version=3;").unwrap();
        drop(conn);
        let original = std::fs::read(&source).unwrap();
        ZaloDb::export_sqlcipher_file_copy(&source, &target).unwrap();
        assert_eq!(std::fs::read(&source).unwrap(), original);
        let key = read_key(&target).unwrap();
        let copied = keyed_connection(&target, &key).unwrap();
        assert_eq!(
            copied
                .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                .unwrap(),
            3
        );
        assert_eq!(
            copied
                .query_row("SELECT value FROM legacy_data", [], |r| r
                    .get::<_, String>(0))
                .unwrap(),
            "preserve"
        );
        let missing = root.join("missing.db");
        assert!(ZaloDb::export_sqlcipher_file_copy(&missing, root.join("other.db")).is_err());
        assert!(!missing.exists());
        drop(copied);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sqlcipher_copy_preserves_source_and_reopens_with_os_protected_key() {
        let root = std::env::temp_dir().join(format!(
            "alochat-cipher-{}-{}",
            std::process::id(),
            rand::random::<u64>()
        ));
        std::fs::create_dir(&root).unwrap();
        let original = root.join("plain.db");
        let target = root.join("encrypted.db");
        let db = ZaloDb::open(&original).unwrap();
        db.upsert_message(&DbMessage {
            msg_id: "test-message".into(),
            cli_msg_id: "test-client".into(),
            thread_id: "synthetic".into(),
            content_text: "Private synthetic message".into(),
            ..Default::default()
        })
        .unwrap();
        db.export_sqlcipher_copy(&target).unwrap();
        assert!(!encrypted_header(&original).unwrap());
        assert!(encrypted_header(&target).unwrap());
        assert!(
            !std::fs::read(&target)
                .unwrap()
                .windows(25)
                .any(|w| w == b"Private synthetic message")
        );
        let reopened = ZaloDb::open(&target).unwrap();
        assert_eq!(reopened.local_message_activity().unwrap()[0].total, 1);
        drop(reopened);
        std::fs::write(pending_path(&target), b"interrupted copy").unwrap();
        assert!(ZaloDb::open(&target).is_err());
        assert_eq!(db.local_message_activity().unwrap()[0].total, 1);
        std::fs::remove_file(pending_path(&target)).unwrap();
        assert!(db.export_sqlcipher_copy(&target).is_err());
        assert!(keyed_connection(&target, &[0; 32]).is_err());
        std::fs::rename(key_path(&target), root.join("preserved-key")).unwrap();
        assert!(ZaloDb::open(&target).is_err());
        assert!(target.exists());
        let incomplete = root.join("incomplete.db");
        write_new_key(&incomplete).unwrap();
        assert!(ZaloDb::open(&incomplete).is_err());
        assert!(!incomplete.exists());
        std::fs::write(&incomplete, []).unwrap();
        assert!(ZaloDb::open(&incomplete).is_err());
        assert_eq!(incomplete.metadata().unwrap().len(), 0);
        assert_eq!(db.local_message_activity().unwrap()[0].total, 1);
        drop(db);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
