BEGIN;

CREATE TABLE IF NOT EXISTS message (
  id TEXT PRIMARY KEY,
  content TEXT NOT NULL,
  created_at TEXT DEFAULT (datetime('now'))
);

COMMIT;
