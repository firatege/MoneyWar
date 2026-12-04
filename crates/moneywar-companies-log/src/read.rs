//! Okuyucu: süzgeçli olaylar, bir tesisin aylık geçmişi ve özet. Süzgeçlerin
//! değerleri her zaman parametre olarak bağlanır.

use rusqlite::{Connection, Row, params, params_from_iter, types::Value};

use crate::LogError;

/// Olay süzgeci; boş alan süzmez.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventFilter {
    pub game: Option<i64>,
    /// İki uç dahil.
    pub months: Option<(u32, u32)>,
    pub kind: Option<String>,
    pub region: Option<i64>,
    /// `firm` / `independent` / `state` / `facility` ve (firmada) numarası.
    pub actor: Option<(String, Option<i64>)>,
    pub facility: Option<i64>,
    pub limit: Option<u32>,
}

impl EventFilter {
    /// `WHERE` cümlesi (sabit metin) ve bağlanacak değerler.
    fn clause(&self) -> (String, Vec<Value>) {
        let mut terms: Vec<&str> = Vec::new();
        let mut values: Vec<Value> = Vec::new();
        if let Some(game) = self.game {
            terms.push("e.game_id = ?");
            values.push(game.into());
        }
        if let Some((from, to)) = self.months {
            terms.push("e.month BETWEEN ? AND ?");
            values.extend([i64::from(from).into(), i64::from(to).into()]);
        }
        if let Some(kind) = &self.kind {
            terms.push("e.kind = ?");
            values.push(kind.clone().into());
        }
        if let Some(region) = self.region {
            terms.push("e.region = ?");
            values.push(region.into());
        }
        if let Some((actor, id)) = &self.actor {
            terms.push("e.actor = ?");
            values.push(actor.clone().into());
            if let Some(id) = id {
                terms.push("e.actor_id = ?");
                values.push((*id).into());
            }
        }
        if let Some(facility) = self.facility {
            terms.push("e.facility = ?");
            values.push(facility.into());
        }
        let clause = if terms.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", terms.join(" AND "))
        };
        (clause, values)
    }
}

/// Bir olay satırı; tür ve pazar adları eklenmiş.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRow {
    pub game: i64,
    pub month: i64,
    pub seq: i64,
    pub kind: String,
    pub actor: String,
    pub actor_id: Option<i64>,
    pub region: Option<i64>,
    pub other_region: Option<i64>,
    pub facility: Option<String>,
    pub good: Option<String>,
    pub partner: Option<String>,
    pub reason: Option<String>,
    pub previous: Option<String>,
    pub amount: Option<i64>,
    pub units: Option<i64>,
    pub price: Option<i64>,
    pub extra: Option<i64>,
    pub before: Option<i64>,
    pub after: Option<i64>,
}

const EVENT_COLUMNS: &str = "
    e.game_id, e.month, e.seq, e.kind, e.actor, e.actor_id, e.region, e.other_region,
    COALESCE(kf.facility, CAST(e.facility AS TEXT)), COALESCE(kg.good, CAST(e.good AS TEXT)),
    COALESCE(m.name, CAST(e.partner AS TEXT)), e.reason, e.previous, e.amount, e.units,
    e.price, e.extra, e.value_before, e.value_after
  FROM events e
  LEFT JOIN kinds kf ON kf.game_id = e.game_id AND kf.kind = e.facility
  LEFT JOIN kinds kg ON kg.game_id = e.game_id AND kg.kind = e.good
  LEFT JOIN markets m ON m.game_id = e.game_id AND m.partner = e.partner";

fn event_row(row: &Row<'_>) -> rusqlite::Result<EventRow> {
    Ok(EventRow {
        game: row.get(0)?,
        month: row.get(1)?,
        seq: row.get(2)?,
        kind: row.get(3)?,
        actor: row.get(4)?,
        actor_id: row.get(5)?,
        region: row.get(6)?,
        other_region: row.get(7)?,
        facility: row.get(8)?,
        good: row.get(9)?,
        partner: row.get(10)?,
        reason: row.get(11)?,
        previous: row.get(12)?,
        amount: row.get(13)?,
        units: row.get(14)?,
        price: row.get(15)?,
        extra: row.get(16)?,
        before: row.get(17)?,
        after: row.get(18)?,
    })
}

/// Süzgece uyan olaylar, oyun, ay ve sıra düzeniyle (en çok `limit`).
pub fn events(conn: &Connection, filter: &EventFilter) -> Result<Vec<EventRow>, LogError> {
    let (clause, mut values) = filter.clause();
    values.push(i64::from(filter.limit.unwrap_or(u32::MAX)).into());
    let sql = format!("SELECT {EVENT_COLUMNS} {clause} ORDER BY e.game_id, e.month, e.seq LIMIT ?");
    let mut query = conn.prepare(&sql)?;
    let rows = query.query_map(params_from_iter(values), event_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Süzgece uyan olayların sayısı (sınırsız).
pub fn count_events(conn: &Connection, filter: &EventFilter) -> Result<i64, LogError> {
    let (clause, values) = filter.clause();
    let sql = format!("SELECT COUNT(*) FROM events e {clause}");
    Ok(conn.query_row(&sql, params_from_iter(values), |row| row.get(0))?)
}

/// Oyundaki türün numarası: numara ya da tesis/mal adı (büyük-küçük harf
/// duyarsız değil; tam ad).
pub fn find_kind(conn: &Connection, game: i64, name: &str) -> Result<Option<i64>, LogError> {
    if let Ok(number) = name.parse::<i64>() {
        return Ok(Some(number));
    }
    let mut query =
        conn.prepare("SELECT kind FROM kinds WHERE game_id = ?1 AND (facility = ?2 OR good = ?2)")?;
    let found: Vec<i64> =
        (query.query_map(params![game, name], |row| row.get(0))?).collect::<Result<_, _>>()?;
    Ok(found.first().copied())
}

/// Bir tesisin bir ayı (`facility_months`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacilityRow {
    pub month: i64,
    pub levels: i64,
    pub independent: i64,
    pub places: i64,
    pub jobs: i64,
    pub staff: i64,
    pub wage: i64,
    pub premium_bps: i64,
    pub price: i64,
    pub stock: i64,
    pub produced: i64,
    pub sold: i64,
    pub sales: i64,
    pub profit: i64,
    pub payout: i64,
    pub cash: i64,
    pub decision: String,
    pub pay_decision: String,
}

fn facility_row(row: &Row<'_>) -> rusqlite::Result<FacilityRow> {
    Ok(FacilityRow {
        month: row.get(0)?,
        levels: row.get(1)?,
        independent: row.get(2)?,
        places: row.get(3)?,
        jobs: row.get(4)?,
        staff: row.get(5)?,
        wage: row.get(6)?,
        premium_bps: row.get(7)?,
        price: row.get(8)?,
        stock: row.get(9)?,
        produced: row.get(10)?,
        sold: row.get(11)?,
        sales: row.get(12)?,
        profit: row.get(13)?,
        payout: row.get(14)?,
        cash: row.get(15)?,
        decision: row.get(16)?,
        pay_decision: row.get(17)?,
    })
}

/// Bir tesisin aylık geçmişi, ay sırasıyla.
pub fn facility_history(
    conn: &Connection,
    game: i64,
    region: i64,
    facility: i64,
) -> Result<Vec<FacilityRow>, LogError> {
    let mut query = conn.prepare(
        "SELECT month, levels, independent, places, jobs, staff, wage, premium_bps, price,
                stock, produced, sold, sales, profit, payout, cash, decision, pay_decision
         FROM facility_months
         WHERE game_id = ?1 AND region = ?2 AND facility = ?3
         ORDER BY month",
    )?;
    let rows = query.query_map(params![game, region, facility], facility_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Bir oyunun özeti.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRow {
    pub game: i64,
    pub rules_set: String,
    pub world: String,
    pub months: i64,
    pub status: String,
    pub events: i64,
    pub facility_rows: i64,
    pub started_at: String,
}

/// Bütün oyunlar, numara sırasıyla.
pub fn games(conn: &Connection) -> Result<Vec<GameRow>, LogError> {
    let mut query = conn.prepare(
        "SELECT g.game_id, g.rules_set, g.world, g.months, g.status, g.events,
                (SELECT COUNT(*) FROM facility_months f WHERE f.game_id = g.game_id),
                g.started_at
         FROM games g ORDER BY g.game_id",
    )?;
    let rows = query.query_map([], |row| {
        Ok(GameRow {
            game: row.get(0)?,
            rules_set: row.get(1)?,
            world: row.get(2)?,
            months: row.get(3)?,
            status: row.get(4)?,
            events: row.get(5)?,
            facility_rows: row.get(6)?,
            started_at: row.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Tür başına olay sayısı (`game` verilirse yalnız o oyunda), türe göre sıralı.
pub fn kind_counts(conn: &Connection, game: Option<i64>) -> Result<Vec<(String, i64)>, LogError> {
    let mut query = conn.prepare(
        "SELECT kind, COUNT(*) FROM events WHERE (?1 IS NULL OR game_id = ?1)
         GROUP BY kind ORDER BY kind",
    )?;
    let rows = query.query_map(params![game], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}
