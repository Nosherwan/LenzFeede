use std::fs;
use std::path::Path;
#[cfg(target_os = "macos")]
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::time::Duration;

#[cfg(target_os = "macos")]
use rusqlite::{params, Connection, OpenFlags};

use crate::error::{AppError, AppResult};

#[cfg(target_os = "macos")]
pub const IDENTIFIER: &str = "com.nosh.lenzfeede";
pub const DB_FILE: &str = "lenzfeede.sqlite3";

const LEGACY_IDENTIFIER: &str = "com.nosh.newsaggregator";
const LEGACY_DB: &str = "news-aggregator.sqlite3";
const SIDECARS: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Move the pre-rename database directory into the new identifier's location
/// and rename the database file. Runs before the connection is opened.
pub fn legacy_data_dir(data_dir: &Path) -> AppResult<()> {
    let Some(parent) = data_dir.parent() else {
        return Ok(());
    };
    let legacy_dir = parent.join(LEGACY_IDENTIFIER);
    if !legacy_dir.exists() {
        return Ok(());
    }

    if !data_dir.exists() {
        fs::rename(&legacy_dir, data_dir).map_err(|error| {
            AppError::db(format!("could not move the previous app data: {error}"))
        })?;
    } else if !data_dir.join(DB_FILE).exists() {
        copy_database(&legacy_dir, data_dir)?;
        remove_legacy_database(&legacy_dir);
    }

    rename_database(data_dir)?;
    Ok(())
}

/// WebKit keeps localStorage under the bundle identifier. Move it too so the
/// chosen theme, accent and sidebar settings survive the rename.
#[cfg(target_os = "macos")]
pub fn legacy_webkit_store(home: &Path) {
    let base = home.join("Library/WebKit");
    let legacy = base.join(LEGACY_IDENTIFIER);
    let current = base.join(IDENTIFIER);
    if !legacy.exists() {
        return;
    }

    if !current.exists() {
        if fs::rename(&legacy, &current).is_ok() {
            return;
        }
    }

    // WebKit may have created the new identifier's store before setup ran.
    // Its per-origin hash changes, so copy the item rows across instead of
    // moving directories.
    let Some(old_db) = find_local_storage(&legacy) else {
        return;
    };
    let Some(new_db) = find_local_storage(&current) else {
        return;
    };
    match copy_preferences(&old_db, &new_db) {
        Ok(()) => {
            if let Err(error) = fs::remove_dir_all(&legacy) {
                eprintln!("could not remove the previous webview preferences: {error}");
            }
        }
        Err(error) => eprintln!("could not migrate the previous webview preferences: {error}"),
    }
}

#[cfg(target_os = "macos")]
fn find_local_storage(root: &Path) -> Option<PathBuf> {
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries = fs::read_dir(&dir).ok()?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.file_name().and_then(|name| name.to_str())
                == Some("localstorage.sqlite3")
            {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn copy_preferences(old_path: &Path, new_path: &Path) -> AppResult<()> {
    let old = Connection::open_with_flags(old_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(AppError::db)?;
    let new = Connection::open(new_path).map_err(AppError::db)?;
    new.busy_timeout(Duration::from_secs(2)).map_err(AppError::db)?;

    let rows = old
        .prepare("SELECT key, value FROM ItemTable")
        .and_then(|mut statement| {
            statement
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .map_err(AppError::db)?;

    let mut insert = new
        .prepare("INSERT OR REPLACE INTO ItemTable (key, value) VALUES (?1, ?2)")
        .map_err(AppError::db)?;
    for (key, value) in rows {
        insert.execute(params![key, value]).map_err(AppError::db)?;
    }
    Ok(())
}

fn copy_database(from: &Path, to: &Path) -> AppResult<()> {
    fs::create_dir_all(to).map_err(|error| {
        AppError::db(format!("could not create the new app data directory: {error}"))
    })?;
    for suffix in database_suffixes() {
        let source = from.join(format!("{LEGACY_DB}{suffix}"));
        if source.exists() {
            fs::copy(&source, to.join(format!("{DB_FILE}{suffix}"))).map_err(|error| {
                AppError::db(format!("could not copy the previous database: {error}"))
            })?;
        }
    }
    Ok(())
}

fn remove_legacy_database(dir: &Path) {
    for suffix in database_suffixes() {
        let _ = fs::remove_file(dir.join(format!("{LEGACY_DB}{suffix}")));
    }
    let _ = fs::remove_dir(dir);
}

fn rename_database(dir: &Path) -> AppResult<()> {
    for suffix in database_suffixes() {
        let source = dir.join(format!("{LEGACY_DB}{suffix}"));
        let target = dir.join(format!("{DB_FILE}{suffix}"));
        if source.exists() && !target.exists() {
            fs::rename(&source, &target).map_err(|error| {
                AppError::db(format!("could not rename the local database: {error}"))
            })?;
        }
    }
    Ok(())
}

fn database_suffixes() -> impl Iterator<Item = &'static str> {
    std::iter::once("").chain(SIDECARS)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "lenzfeede-migrate-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn moves_the_legacy_directory_and_renames_the_database() {
        let root = temp_root("move");
        let legacy = root.join(LEGACY_IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join(LEGACY_DB), b"database").unwrap();
        fs::write(legacy.join(format!("{LEGACY_DB}-wal")), b"wal").unwrap();

        let current = root.join(IDENTIFIER);
        legacy_data_dir(&current).unwrap();

        assert!(!legacy.exists());
        assert_eq!(fs::read(current.join(DB_FILE)).unwrap(), b"database");
        assert_eq!(
            fs::read(current.join(format!("{DB_FILE}-wal"))).unwrap(),
            b"wal"
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn copies_into_an_existing_new_directory_without_overwriting() {
        let root = temp_root("copy");
        let legacy = root.join(LEGACY_IDENTIFIER);
        let current = root.join(IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&current).unwrap();
        fs::write(legacy.join(LEGACY_DB), b"old database").unwrap();
        fs::write(current.join("keep.txt"), b"keep").unwrap();

        legacy_data_dir(&current).unwrap();

        assert_eq!(fs::read(current.join(DB_FILE)).unwrap(), b"old database");
        assert_eq!(fs::read(current.join("keep.txt")).unwrap(), b"keep");
        assert!(!legacy.join(LEGACY_DB).exists());

        let _ = fs::remove_dir_all(root);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn copies_webview_preferences_into_the_new_store() {
        let root = temp_root("prefs");
        let old_path = root.join("old.sqlite3");
        let new_path = root.join("new.sqlite3");
        for path in [&old_path, &new_path] {
            let conn = Connection::open(path).unwrap();
            conn.execute_batch(
                "CREATE TABLE ItemTable (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB NOT NULL ON CONFLICT FAIL);",
            )
            .unwrap();
        }
        let old = Connection::open(&old_path).unwrap();
        old.execute("INSERT INTO ItemTable VALUES ('accent', x'760069006F006C0065007400')", [])
            .unwrap();
        drop(old);

        copy_preferences(&old_path, &new_path).unwrap();

        let new = Connection::open(&new_path).unwrap();
        let value: Vec<u8> = new
            .query_row("SELECT value FROM ItemTable WHERE key = 'accent'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(String::from_utf16_lossy(&value.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()), "violet");

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn leaves_a_current_database_alone() {
        let root = temp_root("current");
        let legacy = root.join(LEGACY_IDENTIFIER);
        let current = root.join(IDENTIFIER);
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&current).unwrap();
        fs::write(legacy.join(LEGACY_DB), b"old").unwrap();
        fs::write(current.join(DB_FILE), b"current").unwrap();

        legacy_data_dir(&current).unwrap();

        assert_eq!(fs::read(current.join(DB_FILE)).unwrap(), b"current");

        let _ = fs::remove_dir_all(root);
    }
}
