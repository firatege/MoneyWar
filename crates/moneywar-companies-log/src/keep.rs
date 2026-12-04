//! Kaydın bakımı: oyun silme ve hangi oyunların kalacağı kararı. Karar saftır
//! (`removals`), silme ayrı.

use rusqlite::params;

use crate::{Log, LogError, read::GameRow};

/// Bir oyunun bütün satırları; tablo adları sabittir.
const TABLES: [&str; 5] = ["events", "facility_months", "kinds", "markets", "games"];

/// Bu sürümde bulunması istenen oyunlar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub app_version: String,
    pub rules_set: String,
    pub rules_hash: String,
    pub months: i64,
    /// Dünya adları, kayıt sırasıyla.
    pub worlds: Vec<String>,
}

impl Wanted {
    fn matches(&self, g: &GameRow) -> bool {
        g.rules_set == self.rules_set
            && g.rules_hash == self.rules_hash
            && g.months == self.months
            && self.worlds.contains(&g.world)
    }
}

/// `1.2.3` sıralama anahtarı; okunamayan sürüm en eski sayılır.
fn version_key(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.').map(str::parse::<u64>);
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b)), Some(Ok(c)), None) => Some((a, b, c)),
        _ => None,
    }
}

/// Silinecek oyunlar:
/// - bitmemiş olanlar (`running` ya da `failed`: yarım kalmış ya da bozuk),
/// - bu sürümde istenmeyenler (başka kural, ay, dünya) ve aynı dünyanın
///   ikinci kopyası,
/// - bu sürüm dışında en yeni `keep_other_versions` sürüme girmeyenler.
pub fn removals(games: &[GameRow], wanted: &Wanted, keep_other_versions: usize) -> Vec<i64> {
    let mut others: Vec<&str> = (games.iter())
        .map(|g| g.app_version.as_str())
        .filter(|v| *v != wanted.app_version)
        .collect();
    others.sort_unstable_by(|a, b| version_key(b).cmp(&version_key(a)).then(b.cmp(a)));
    others.dedup();
    let kept_versions = &others[..others.len().min(keep_other_versions)];
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for g in games {
        let keep = if g.status != "done" {
            false
        } else if g.app_version == wanted.app_version {
            let keep = wanted.matches(g) && !seen.contains(&g.world.as_str());
            if keep {
                seen.push(&g.world);
            }
            keep
        } else {
            kept_versions.contains(&g.app_version.as_str())
        };
        if !keep {
            out.push(g.game);
        }
    }
    out
}

/// Bu sürümün tamamlanmış, istenen dünyaları (silmeden sonra çağrılır).
pub fn done_worlds(games: &[GameRow], wanted: &Wanted) -> Vec<String> {
    (games.iter())
        .filter(|g| g.status == "done" && g.app_version == wanted.app_version)
        .filter(|g| wanted.matches(g))
        .map(|g| g.world.clone())
        .collect()
}

impl Log {
    /// Oyunun bütün satırlarını tek işlemde siler.
    pub fn remove_game(&mut self, game: i64) -> Result<(), LogError> {
        let tx = self.conn.transaction()?;
        for table in TABLES {
            tx.execute(
                &format!("DELETE FROM {table} WHERE game_id = ?1"),
                params![game],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// WAL dosyasını veritabanına işler ve kısaltır (uzun yazımdan sonra).
    pub fn checkpoint(&self) -> Result<(), LogError> {
        self.conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(game: i64, version: &str, world: &str, status: &str) -> GameRow {
        GameRow {
            game,
            app_version: version.to_owned(),
            rules_hash: "h".to_owned(),
            rules_set: "country".to_owned(),
            world: world.to_owned(),
            months: 500,
            status: status.to_owned(),
            events: 0,
            facility_rows: 0,
            started_at: String::new(),
        }
    }

    fn wanted() -> Wanted {
        Wanted {
            app_version: "0.19.0".to_owned(),
            rules_set: "country".to_owned(),
            rules_hash: "h".to_owned(),
            months: 500,
            worlds: vec!["a".to_owned(), "b".to_owned()],
        }
    }

    #[test]
    fn keeps_the_current_and_two_newest_other_versions() {
        let games = [
            row(1, "0.9.0", "a", "done"),
            row(2, "0.17.0", "a", "done"),
            row(3, "0.18.0", "a", "done"),
            row(4, "0.18.1", "a", "done"),
            row(5, "0.19.0", "a", "done"),
            row(6, "garbage", "a", "done"),
        ];
        assert_eq!(removals(&games, &wanted(), 2), vec![1, 2, 6]);
        assert_eq!(removals(&games, &wanted(), 0), vec![1, 2, 3, 4, 6]);
    }

    #[test]
    fn removes_unfinished_unwanted_and_duplicate_games() {
        let mut other_hash = row(4, "0.19.0", "b", "done");
        other_hash.rules_hash = "x".to_owned();
        let mut short = row(5, "0.19.0", "b", "done");
        short.months = 36;
        let games = [
            row(1, "0.19.0", "a", "done"),
            row(2, "0.19.0", "a", "done"),
            row(3, "0.19.0", "b", "running"),
            other_hash,
            short,
            row(6, "0.19.0", "z", "done"),
            row(7, "0.18.0", "a", "failed"),
        ];
        assert_eq!(removals(&games, &wanted(), 2), vec![2, 3, 4, 5, 6, 7]);
        assert_eq!(done_worlds(&games[..1], &wanted()), vec!["a".to_owned()]);
    }

    #[test]
    fn version_keys_sort_numerically() {
        assert!(version_key("0.10.0") > version_key("0.9.9"));
        assert_eq!(version_key("1.2"), None);
        assert_eq!(version_key("1.2.3.4"), None);
    }
}
