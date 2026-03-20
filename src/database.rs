use rusqlite::{Connection, Result, params};
use std::{fs, path::Path, sync::Arc};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::event::{EventBody, EventBus, EventData};

#[derive(Debug)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn init(path: &Path) -> Result<Self, ()> {
        if let Some(parent) = path.parent() {
            let folder = fs::create_dir_all(parent);
            let Ok(_) = folder else {
                eprintln!("Failed to create misc folder: {:?}", folder);
                return Err(());
            };
        }

        let conn = Connection::open(path);
        let Ok(conn) = conn else {
            eprintln!("Failed to open database: {:?}", conn);
            return Err(());
        };

        let migration = fs::read_to_string("src/misc/migration.sql");
        let Ok(migration) = migration else {
            eprintln!("Failed to read migration file: {:?}", migration);
            return Err(());
        };

        // ========= PRAGMA persistente ========= //
        _ = conn.pragma_update(None, "journal_mode", &"WAL");

        // ========= PRAGMA por conexión ========= //
        _ = conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA synchronous = NORMAL;
            PRAGMA cache_size = -10000;
            PRAGMA busy_timeout = 5000;
            PRAGMA temp_store = MEMORY;
        "#,
        );

        // ========= Migraciones ========= //
        _ = conn.execute_batch(&migration);

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn send_from_event(&self, event: Arc<EventBus>) {
        let tx = event.tx.clone();
        let mut rx = tx.subscribe();
        let conn = self.conn.clone();
        tokio::spawn(async move {
            while let Ok(body) = rx.recv().await {
                match body.data {
                    EventData::SaveMessage(content) => {
                        _ = add_message(conn.clone(), content.clone()).await;
                        _ = tx.send(EventBody::new(EventData::SendMessage(format!(
                            "Saved: {}",
                            content
                        ))));
                    }
                    _ => {}
                }
            }
        });
    }
}

async fn add_message(conn: Arc<Mutex<Connection>>, content: String) -> Result<String, ()> {
    let id = Uuid::now_v7().to_string();

    let conn_cp = conn.lock().await;
    let result = conn_cp.execute(
        r#"
            INSERT INTO message (
                id, content
            )
            VALUES (
                ?1, ?2
            );
        "#,
        params![id, content],
    );

    let Ok(_) = result else {
        eprintln!("Failed to add message: {:?}", result);
        return Err(());
    };

    Ok(id)
}
