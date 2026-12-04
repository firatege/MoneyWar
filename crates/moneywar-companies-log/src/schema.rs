//! Şema: tekrar çalıştırılabilir (`IF NOT EXISTS`) ve sürümlü.

use rusqlite::{Connection, OptionalExtension};

use crate::LogError;

/// Şema değişince artar; eski dosya okunmaz (oyunlar yeniden üretilebilir).
pub const SCHEMA_VERSION: i64 = 1;

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS schema_version (
  version INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS games (
  game_id     INTEGER PRIMARY KEY,
  started_at  TEXT    NOT NULL,
  app_version TEXT    NOT NULL,
  rules_set   TEXT    NOT NULL,
  rules_hash  TEXT    NOT NULL,
  has_firms   INTEGER NOT NULL,
  tie_seed    INTEGER,
  world       TEXT    NOT NULL,
  months      INTEGER NOT NULL,
  status      TEXT    NOT NULL CHECK (status IN ('running', 'done', 'failed')),
  events      INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS kinds (
  game_id  INTEGER NOT NULL REFERENCES games(game_id),
  kind     INTEGER NOT NULL,
  facility TEXT    NOT NULL,
  good     TEXT    NOT NULL,
  PRIMARY KEY (game_id, kind)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS markets (
  game_id INTEGER NOT NULL REFERENCES games(game_id),
  partner INTEGER NOT NULL,
  name    TEXT    NOT NULL,
  PRIMARY KEY (game_id, partner)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS events (
  game_id      INTEGER NOT NULL REFERENCES games(game_id),
  month        INTEGER NOT NULL,
  seq          INTEGER NOT NULL,
  kind         TEXT    NOT NULL,
  actor        TEXT    NOT NULL,
  actor_id     INTEGER,
  region       INTEGER,
  other_region INTEGER,
  facility     INTEGER,
  good         INTEGER,
  partner      INTEGER,
  reason       TEXT,
  previous     TEXT,
  amount       INTEGER,
  units        INTEGER,
  price        INTEGER,
  extra        INTEGER,
  value_before INTEGER,
  value_after  INTEGER,
  PRIMARY KEY (game_id, month, seq)
) WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS events_kind  ON events (game_id, kind, month);
CREATE INDEX IF NOT EXISTS events_place ON events (game_id, region, facility, month);
CREATE INDEX IF NOT EXISTS events_actor ON events (game_id, actor, actor_id, month);

CREATE TABLE IF NOT EXISTS facility_months (
  game_id      INTEGER NOT NULL REFERENCES games(game_id),
  month        INTEGER NOT NULL,
  region       INTEGER NOT NULL,
  facility     INTEGER NOT NULL,
  levels       INTEGER NOT NULL,
  independent  INTEGER NOT NULL,
  places       INTEGER NOT NULL,
  jobs         INTEGER NOT NULL,
  staff        INTEGER NOT NULL,
  wage         INTEGER NOT NULL,
  premium_bps  INTEGER NOT NULL,
  price        INTEGER NOT NULL,
  stock        INTEGER NOT NULL,
  produced     INTEGER NOT NULL,
  sold         INTEGER NOT NULL,
  sales        INTEGER NOT NULL,
  profit       INTEGER NOT NULL,
  payout       INTEGER NOT NULL,
  cash         INTEGER NOT NULL,
  decision     TEXT    NOT NULL,
  pay_decision TEXT    NOT NULL,
  PRIMARY KEY (game_id, region, facility, month)
) WITHOUT ROWID;
";

/// Tabloları kurar (varsa dokunmaz) ve sürümü denetler.
pub(crate) fn create(conn: &Connection) -> Result<(), LogError> {
    conn.execute_batch(TABLES)?;
    let found: Option<i64> = conn
        .query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    if found.is_none() {
        conn.execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            [SCHEMA_VERSION],
        )?;
    }
    check(conn)
}

/// Sürüm satırı bu programınkiyle aynı olmalı (salt okunur bağlantıda da).
pub(crate) fn check(conn: &Connection) -> Result<(), LogError> {
    let found: Option<i64> = conn
        .query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    match found {
        None => Err(LogError::Schema {
            found: 0,
            expected: SCHEMA_VERSION,
        }),
        Some(version) if version == SCHEMA_VERSION => Ok(()),
        Some(found) => Err(LogError::Schema {
            found,
            expected: SCHEMA_VERSION,
        }),
    }
}
