use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{
    DATABASE_NAME, INITIAL_MIGRATION, StorageError, migrate, open_connection as initialize,
    schema_objects,
};
use rusqlite::Connection;

pub(super) struct TestDirectory(pub(super) PathBuf);

impl TestDirectory {
    pub(super) fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "block-games-sqlite-test-{}-{}",
                std::process::id(),
                NEXT_ID.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("Cannot create isolated test directory: {error}"),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn version(connection: &Connection) -> i64 {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

fn count(connection: &Connection) -> i64 {
    connection
        .query_row("SELECT count(*) FROM high_scores", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn fresh_database_and_successive_launches_preserve_records() {
    let directory = TestDirectory::new();
    let data = directory.0.join("app-data");
    {
        let connection = initialize(&data).unwrap();
        assert!(data.join(DATABASE_NAME).is_file());
        assert_eq!(version(&connection), 1);
        assert_eq!(count(&connection), 0);
        connection
            .execute(
                "INSERT INTO high_scores VALUES (?1, ?2, ?3)",
                ("snake", "normal", 42_i64),
            )
            .unwrap();
    }
    let previous_schema_version = {
        let connection = Connection::open(data.join(DATABASE_NAME)).unwrap();
        connection
            .query_row("PRAGMA schema_version", [], |row| row.get::<_, i64>(0))
            .unwrap()
    };
    let connection = initialize(&data).unwrap();
    assert_eq!(version(&connection), 1);
    assert_eq!(count(&connection), 1);
    let score: i64 = connection
        .query_row(
            "SELECT score FROM high_scores WHERE game_id = 'snake' AND difficulty = 'normal'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(score, 42);
    let schema_version: i64 = connection
        .query_row("PRAGMA schema_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(schema_version, previous_schema_version);
}

#[test]
fn schema_rejects_invalid_values_and_duplicate_pairs() {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection, INITIAL_MIGRATION).unwrap();
    let insert = "INSERT INTO high_scores VALUES (?1, ?2, ?3)";
    for (game, difficulty, score) in [
        ("snake", "normal", -1_i64),
        ("snake", "normal", 4_294_967_296),
        ("snake", "unknown", 1),
        ("  ", "normal", 1),
    ] {
        assert!(
            connection
                .execute(insert, (game, difficulty, score))
                .is_err()
        );
    }
    assert!(
        connection
            .execute(
                "INSERT INTO high_scores VALUES ('snake', 'normal', 1.5)",
                []
            )
            .is_err()
    );
    connection
        .execute(insert, ("snake", "easy", 0_i64))
        .unwrap();
    connection
        .execute(insert, ("snake", "hard", 4_294_967_295_i64))
        .unwrap();
    connection.execute(insert, ("tank", "easy", 1_i64)).unwrap();
    assert!(
        connection
            .execute(insert, ("snake", "easy", 2_i64))
            .is_err()
    );
    assert_eq!(count(&connection), 3);
}

#[test]
fn failed_migration_rolls_back_and_can_be_retried() {
    let mut connection = Connection::open_in_memory().unwrap();
    let broken_migration = format!("{INITIAL_MIGRATION}\nINVALID SQL;");
    assert!(migrate(&mut connection, &broken_migration).is_err());
    assert_eq!(version(&connection), 0);
    assert!(schema_objects(&connection).unwrap().is_empty());
    migrate(&mut connection, INITIAL_MIGRATION).unwrap();
    assert_eq!(version(&connection), 1);
    assert_eq!(count(&connection), 0);
}

#[test]
fn unknown_and_future_databases_are_preserved() {
    for schema_version in [0, 1, 9] {
        let directory = TestDirectory::new();
        let database = directory.0.join(DATABASE_NAME);
        {
            let connection = Connection::open(&database).unwrap();
            connection
                .execute_batch(
                    "CREATE TABLE legacy (value TEXT); INSERT INTO legacy VALUES ('keep');",
                )
                .unwrap();
            connection
                .pragma_update(None, "user_version", schema_version)
                .unwrap();
        }
        let result = initialize(&directory.0);
        if schema_version == 9 {
            assert!(matches!(result, Err(StorageError::UnsupportedVersion(9))));
        } else {
            assert!(matches!(result, Err(StorageError::IncompatibleSchema)));
        }
        let connection = Connection::open(database).unwrap();
        assert_eq!(version(&connection), schema_version);
        let value: String = connection
            .query_row("SELECT value FROM legacy", [], |row| row.get(0))
            .unwrap();
        assert_eq!(value, "keep");
        assert_eq!(schema_objects(&connection).unwrap().len(), 1);
    }
}

#[test]
fn a_version_one_schema_with_different_constraints_is_rejected() {
    let mut connection = Connection::open_in_memory().unwrap();
    let modified = INITIAL_MIGRATION.replace("'easy'", "'EASY'");
    connection.execute_batch(&modified).unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    assert!(matches!(
        migrate(&mut connection, INITIAL_MIGRATION),
        Err(StorageError::IncompatibleSchema)
    ));
    assert_eq!(version(&connection), 1);
    assert_eq!(count(&connection), 0);
}

#[test]
fn schema_accepts_windows_and_unix_line_endings() {
    let mut connection = Connection::open_in_memory().unwrap();
    let unix_sql = INITIAL_MIGRATION.replace("\r\n", "\n");
    let windows_sql = unix_sql.replace('\n', "\r\n");
    connection.execute_batch(&windows_sql).unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    migrate(&mut connection, INITIAL_MIGRATION).unwrap();
    assert_eq!(version(&connection), 1);
}

#[test]
fn successive_process_launches_reopen_the_same_database() {
    const CHILD_DIRECTORY: &str = "BLOCK_GAMES_TEST_SQLITE_CHILD_DIRECTORY";
    const CHILD_RUN: &str = "BLOCK_GAMES_TEST_SQLITE_CHILD_RUN";
    if let Some(directory) = std::env::var_os(CHILD_DIRECTORY) {
        let connection = initialize(&PathBuf::from(directory)).unwrap();
        assert_eq!(version(&connection), 1);
        match std::env::var(CHILD_RUN).unwrap().as_str() {
            "first" => {
                assert_eq!(count(&connection), 0);
                connection
                    .execute("INSERT INTO high_scores VALUES ('snake', 'hard', 7)", [])
                    .unwrap();
            }
            "second" => {
                let score: i64 = connection
                    .query_row("SELECT score FROM high_scores", [], |row| row.get(0))
                    .unwrap();
                assert_eq!(score, 7);
                assert_eq!(count(&connection), 1);
            }
            _ => panic!("Unknown test launch"),
        }
        return;
    }

    let directory = TestDirectory::new();
    for run in ["first", "second"] {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "storage::tests::successive_process_launches_reopen_the_same_database",
            ])
            .env(CHILD_DIRECTORY, &directory.0)
            .env(CHILD_RUN, run)
            .output()
            .unwrap();
        assert!(
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "Child launch failed: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
