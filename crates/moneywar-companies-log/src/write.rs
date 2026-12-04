//! Yazıcı: oyun başına bir `games` satırı, ay başına tek işlemle olaylar ve
//! tesis satırları. Yalnız ekleme; `UPDATE` yalnız oyunun durum satırında.

use std::path::Path;

use moneywar_companies::{Event, Kind};
use rusqlite::{Connection, Transaction, params};

use crate::{FacilityMonth, GameInfo, LogError, schema};

/// Bir veritabanı dosyası.
#[derive(Debug)]
pub struct Log {
    pub(crate) conn: Connection,
}

/// Sayı veritabanının tam sayısına sığmalı.
pub(crate) fn int<T: TryInto<i64>>(value: T) -> Result<i64, LogError> {
    value.try_into().map_err(|_| LogError::Overflow)
}

fn opt<T: TryInto<i64>>(value: Option<T>) -> Result<Option<i64>, LogError> {
    value.map(int).transpose()
}

impl Log {
    /// Dosyayı açar (yoksa kurar), WAL kipine geçer, şemayı kurar ve denetler.
    pub fn open(path: &Path) -> Result<Self, LogError> {
        let conn = Connection::open(path)?;
        let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(LogError::Invalid(format!("WAL kipi açılamadı: {mode}")));
        }
        conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
        schema::create(&conn)?;
        Ok(Self { conn })
    }

    /// Okuma için bağlantı.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Yeni oyun: `games`, tür ve pazar adları. Oyunun numarasını döner.
    pub fn start_game(&mut self, info: &GameInfo) -> Result<i64, LogError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO games (started_at, app_version, rules_set, rules_hash, has_firms,
                                tie_seed, world, months, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'running')",
            params![
                info.started_at,
                info.app_version,
                info.rules_set,
                info.rules_hash,
                info.has_firms,
                opt(info.tie_seed)?,
                info.world,
                info.months,
            ],
        )?;
        let game = tx.last_insert_rowid();
        for (kind, facility, good) in &info.kinds {
            tx.execute(
                "INSERT INTO kinds (game_id, kind, facility, good) VALUES (?1, ?2, ?3, ?4)",
                params![game, int(kind.number())?, facility, good],
            )?;
        }
        for (partner, name) in info.markets.iter().enumerate() {
            tx.execute(
                "INSERT INTO markets (game_id, partner, name) VALUES (?1, ?2, ?3)",
                params![game, int(partner)?, name],
            )?;
        }
        tx.commit()?;
        Ok(game)
    }

    /// Bir ayın olayları (üretim sırasıyla) ve tesis satırları, tek işlemde.
    pub fn write_month(
        &mut self,
        game: i64,
        events: &[Event],
        facilities: &[FacilityMonth],
    ) -> Result<(), LogError> {
        let tx = self.conn.transaction()?;
        insert_events(&tx, game, events)?;
        insert_facilities(&tx, game, facilities)?;
        tx.commit()?;
        Ok(())
    }

    /// Oyunun sonu: durum ve olay sayısı.
    pub fn finish_game(&self, game: i64, done: bool, events: u64) -> Result<(), LogError> {
        let status = if done { "done" } else { "failed" };
        self.conn.execute(
            "UPDATE games SET status = ?1, events = ?2 WHERE game_id = ?3",
            params![status, int(events)?, game],
        )?;
        Ok(())
    }
}

fn insert_events(tx: &Transaction<'_>, game: i64, events: &[Event]) -> Result<(), LogError> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO events (game_id, month, seq, kind, actor, actor_id, region, other_region,
                             facility, good, partner, reason, previous, amount, units, price,
                             extra, value_before, value_after)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                 ?18, ?19)",
    )?;
    for (seq, e) in events.iter().enumerate() {
        insert.execute(params![
            game,
            e.month,
            int(seq)?,
            e.kind.code(),
            e.actor.code(),
            opt(e.actor.id())?,
            opt(e.region)?,
            opt(e.other_region)?,
            opt(e.facility.map(Kind::number))?,
            opt(e.good.map(Kind::number))?,
            opt(e.partner)?,
            e.reason,
            e.previous,
            e.amount,
            e.units,
            e.price,
            e.extra,
            e.before,
            e.after,
        ])?;
    }
    Ok(())
}

fn insert_facilities(
    tx: &Transaction<'_>,
    game: i64,
    rows: &[FacilityMonth],
) -> Result<(), LogError> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO facility_months (game_id, month, region, facility, levels, independent,
                                      places, jobs, staff, wage, premium_bps, price, stock,
                                      produced, sold, sales, profit, payout, cash, decision,
                                      pay_decision)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                 ?18, ?19, ?20, ?21)",
    )?;
    for f in rows {
        insert.execute(params![
            game,
            f.month,
            int(f.region)?,
            int(f.facility.number())?,
            f.levels,
            f.independent,
            int(f.places)?,
            int(f.jobs)?,
            int(f.staff)?,
            int(f.wage)?,
            f.premium_bps,
            int(f.price)?,
            int(f.stock)?,
            int(f.produced)?,
            int(f.sold)?,
            int(f.sales)?,
            f.profit,
            int(f.payout)?,
            int(f.cash)?,
            f.decision,
            f.pay_decision,
        ])?;
    }
    Ok(())
}
