use std::error::Error;
use std::fmt;
use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

pub mod scores;

const DATABASE_NAME: &str = "block-games.sqlite3";
const SCHEMA_VERSION: i64 = 1;
const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_initial.sql");

#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    Sqlite(Box<dyn Error + Send + Sync>),
    UnsupportedVersion(i64),
    IncompatibleSchema,
    InvalidData(&'static str),
    LockPoisoned,
}

#[derive(Default)]
pub struct ScoreAccess {
    store: Option<scores::ScoreStore>,
}

impl ScoreAccess {
    pub fn open(&mut self, directory: &Path) -> Option<&scores::ScoreStore> {
        if self.store.is_none() {
            match initialize(directory) {
                Ok(store) => self.store = Some(store),
                Err(error) => eprintln!("Failed to initialize SQLite storage: {error}"),
            }
        }
        self.store.as_ref()
    }

    pub fn store(&self) -> Option<&scores::ScoreStore> {
        self.store.as_ref()
    }

    pub fn reopen(&mut self, directory: &Path) -> Option<&scores::ScoreStore> {
        self.store = None;
        self.open(directory)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "application data directory: {error}"),
            Self::Sqlite(error) => write!(formatter, "SQLite: {error}"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported SQLite schema version {version}")
            }
            Self::IncompatibleSchema => write!(formatter, "incompatible SQLite schema"),
            Self::InvalidData(message) => write!(formatter, "invalid SQLite data: {message}"),
            Self::LockPoisoned => write!(formatter, "SQLite connection lock poisoned"),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Sqlite(error) => Some(error.as_ref()),
            Self::UnsupportedVersion(_)
            | Self::IncompatibleSchema
            | Self::InvalidData(_)
            | Self::LockPoisoned => None,
        }
    }
}

impl From<std::io::Error> for StorageError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(Box::new(error))
    }
}

pub fn initialize(data_directory: &Path) -> Result<scores::ScoreStore, StorageError> {
    Ok(scores::ScoreStore::new(open_connection(data_directory)?))
}

fn open_connection(data_directory: &Path) -> Result<Connection, StorageError> {
    fs::create_dir_all(data_directory)?;
    let mut connection = Connection::open(data_directory.join(DATABASE_NAME))?;
    connection.busy_timeout(Duration::from_millis(250))?;
    migrate(&mut connection, INITIAL_MIGRATION)?;
    Ok(connection)
}

fn migrate(connection: &mut Connection, initial_migration: &str) -> Result<(), StorageError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = transaction.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    match version {
        0 => {
            if !schema_objects(&transaction)?.is_empty() {
                return Err(StorageError::IncompatibleSchema);
            }
            transaction.execute_batch(initial_migration)?;
            transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        SCHEMA_VERSION => {
            let objects = schema_objects(&transaction)?;
            let expected = INITIAL_MIGRATION.trim().trim_end_matches(';').trim_end();
            if objects.len() != 1
                || objects[0].0 != "table"
                || objects[0].1 != "high_scores"
                || normalize_line_endings(objects[0].2.trim()) != normalize_line_endings(expected)
            {
                return Err(StorageError::IncompatibleSchema);
            }
        }
        other => return Err(StorageError::UnsupportedVersion(other)),
    }
    transaction.commit()?;
    Ok(())
}

fn schema_objects(connection: &Connection) -> rusqlite::Result<Vec<(String, String, String)>> {
    let mut statement = connection.prepare(
        "SELECT type, name, coalesce(sql, '') FROM sqlite_schema
         WHERE name NOT GLOB 'sqlite_*' ORDER BY type, name",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    rows.collect()
}

fn normalize_line_endings(sql: &str) -> String {
    sql.replace("\r\n", "\n")
}

#[cfg(test)]
pub(crate) fn test_store() -> scores::ScoreStore {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection, INITIAL_MIGRATION).unwrap();
    scores::ScoreStore::new(connection)
}

#[cfg(test)]
pub(crate) mod tests;
