//! Şirket oyununun olay kaydı.
//!
//! ```text
//! nice -n 19 cargo run --release -j 6 -p moneywar-companies-log --bin company-log -- \
//!     record country --games 3 --months 500
//! company-log events   [--db P] [--game G] [--month A..B] [--kind K] [--region R]
//!                      [--actor firm:2|independent|state|facility] [--type T] [--limit N]
//! company-log facility [--db P] --game G --region R --type T [--month A..B]
//! company-log summary  [--db P]
//! ```
//!
//! Varsayılan veritabanı `target/companies/games.db`. Bölge numara (0–6) ya da
//! adıyla (`Ege`), tür numara ya da tesis/mal adıyla verilir. Para kuruştur.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail};
use moneywar_companies::Simulation;
use moneywar_companies_log::{
    GameInfo, Log, RuleSet,
    read::{self, EventFilter, EventRow},
    record_game,
};
use moneywar_society::Region;

const DEFAULT_DB: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../target/companies/games.db"
);
const DEFAULT_LIMIT: u32 = 200;

const USAGE: &str = "kullanım:
  company-log record <food|country> [--games N] [--months M] [--db P]
  company-log events [--db P] [--game G] [--month A..B] [--kind K] [--region R]
                     [--actor firm:F|independent|state|facility] [--type T] [--limit N]
  company-log facility [--db P] --game G --region R --type T [--month A..B]
  company-log summary [--db P]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Hata: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<()> {
    let (command, rest) = args.split_first().ok_or_else(|| anyhow!(USAGE))?;
    let (positional, options) = parse(rest)?;
    let db = options
        .get("db")
        .map_or_else(|| PathBuf::from(DEFAULT_DB), PathBuf::from);
    match (command.as_str(), positional.as_slice()) {
        ("record", [set]) => record(set, &options, &db),
        ("events", []) => print_events(&options, &db),
        ("facility", []) => print_facility(&options, &db),
        ("summary", []) => summary(&db),
        _ => bail!(USAGE),
    }
}

type Options = BTreeMap<String, String>;

/// `--ad değer` çiftleri ve konumlu argümanlar.
fn parse(args: &[String]) -> Result<(Vec<String>, Options)> {
    let mut positional = Vec::new();
    let mut options = Options::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if let Some(name) = arg.strip_prefix("--") {
            let value = it
                .next()
                .ok_or_else(|| anyhow!("--{name} için değer yok"))?;
            options.insert(name.to_owned(), value.clone());
        } else {
            positional.push(arg.clone());
        }
    }
    Ok((positional, options))
}

fn number<T: std::str::FromStr>(options: &Options, name: &str) -> Result<Option<T>> {
    (options.get(name))
        .map(|v| v.parse().map_err(|_| anyhow!("--{name}: sayı değil: {v}")))
        .transpose()
}

fn open(db: &Path) -> Result<Log> {
    if let Some(dir) = db.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("{} kurulamadı", dir.display()))?;
    }
    Log::open(db).with_context(|| format!("{} açılamadı", db.display()))
}

fn record(set: &str, options: &Options, db: &Path) -> Result<()> {
    let set = RuleSet::named(set)?;
    let count = number::<usize>(options, "games")?.unwrap_or(1);
    let months = number::<u32>(options, "months")?.unwrap_or(500);
    if count == 0 || count > set.games.len() {
        bail!("--games 1..{} olmalı", set.games.len());
    }
    let mut log = open(db)?;
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default();
    for game in set.games.iter().take(count) {
        let clock = Instant::now();
        let simulation = Simulation::new(&game.scenario, &set.rules)?;
        let info = GameInfo::new(&set, game, (&simulation, months), &started);
        let done = record_game(&mut log, &simulation, &info)?;
        println!(
            "oyun {} {}/{}: {} ay, {} olay, {} tesis satırı ({:.1} s)",
            done.game,
            set.name,
            game.name,
            months,
            done.events,
            done.facility_rows,
            clock.elapsed().as_secs_f64()
        );
    }
    println!("Veritabanı: {}", db.display());
    Ok(())
}

/// Bölge: numara ya da Türkçe adı (`Ege`, `Doğu Anadolu`).
fn region(text: &str) -> Result<i64> {
    if let Ok(number) = text.parse::<usize>()
        && number < Region::COUNT
    {
        return i64::try_from(number).map_err(Into::into);
    }
    let found = (Region::ALL.iter()).position(|r| r.name().eq_ignore_ascii_case(text));
    let at = found.ok_or_else(|| anyhow!("bölge yok: {text}"))?;
    Ok(i64::try_from(at)?)
}

fn months(options: &Options) -> Result<Option<(u32, u32)>> {
    let Some(text) = options.get("month") else {
        return Ok(None);
    };
    let (from, to) = text.split_once("..").unwrap_or((text, text));
    let parse = |v: &str| v.parse::<u32>().map_err(|_| anyhow!("--month: {text}"));
    Ok(Some((parse(from)?, parse(to)?)))
}

fn actor(text: &str) -> Result<(String, Option<i64>)> {
    if let Some(id) = text.strip_prefix("firm:") {
        return Ok(("firm".to_owned(), Some(id.parse()?)));
    }
    match text {
        "firm" | "independent" | "state" | "facility" => Ok((text.to_owned(), None)),
        _ => text
            .parse()
            .map(|id| ("firm".to_owned(), Some(id)))
            .map_err(|_| anyhow!("--actor: firm:F | F | independent | state | facility")),
    }
}

fn filter(options: &Options, log: &Log) -> Result<EventFilter> {
    let game = number::<i64>(options, "game")?;
    let facility = match options.get("type") {
        None => None,
        Some(name) => {
            let game = game.ok_or_else(|| anyhow!("--type için --game gerekir"))?;
            let kind = read::find_kind(log.connection(), game, name)?;
            Some(kind.ok_or_else(|| anyhow!("tür yok: {name}"))?)
        }
    };
    Ok(EventFilter {
        game,
        months: months(options)?,
        kind: options.get("kind").cloned(),
        region: options.get("region").map(|r| region(r)).transpose()?,
        actor: options.get("actor").map(|a| actor(a)).transpose()?,
        facility,
        limit: Some(number(options, "limit")?.unwrap_or(DEFAULT_LIMIT)),
    })
}

fn region_name(index: Option<i64>) -> &'static str {
    (index.and_then(|i| usize::try_from(i).ok()))
        .and_then(|i| Region::ALL.get(i))
        .map_or("-", |r| r.name())
}

fn cell<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

fn print_events(options: &Options, db: &Path) -> Result<()> {
    let log = open(db)?;
    let filter = filter(options, &log)?;
    let rows = read::events(log.connection(), &filter)?;
    let total = read::count_events(log.connection(), &filter)?;
    println!(
        "{:>4} {:>4} {:>4} {:<26} {:<14} {:<16} {:<16} {:<16} {:<16} {:<18} {:>12} {:>8} {:>9} {:>9} {:>12} {:>12}",
        "oyun",
        "ay",
        "sıra",
        "tür",
        "yapan",
        "bölge",
        "diğer uç",
        "tesis",
        "mal",
        "neden",
        "tutar",
        "birim",
        "fiyat",
        "ek",
        "önce",
        "sonra"
    );
    for row in &rows {
        println!("{}", event_line(row));
    }
    println!("{} / {total} olay gösterildi", rows.len());
    Ok(())
}

fn event_line(r: &EventRow) -> String {
    let actor = match r.actor_id {
        Some(id) => format!("{}:{id}", r.actor),
        None => r.actor.clone(),
    };
    let other = r.partner.clone().map_or_else(
        || region_name(r.other_region).to_owned(),
        |p| format!("{p}/{}", region_name(r.other_region)),
    );
    let reason = match (&r.previous, &r.reason) {
        (Some(p), Some(n)) => format!("{p}>{n}"),
        (None, n) => cell(n.as_ref()),
        (Some(p), None) => format!("{p}>"),
    };
    format!(
        "{:>4} {:>4} {:>4} {:<26} {:<14} {:<16} {:<16} {:<16} {:<16} {:<18} {:>12} {:>8} {:>9} {:>9} {:>12} {:>12}",
        r.game,
        r.month,
        r.seq,
        r.kind,
        actor,
        region_name(r.region),
        other,
        cell(r.facility.as_ref()),
        cell(r.good.as_ref()),
        reason,
        cell(r.amount),
        cell(r.units),
        cell(r.price),
        cell(r.extra),
        cell(r.before),
        cell(r.after),
    )
}

fn print_facility(options: &Options, db: &Path) -> Result<()> {
    let log = open(db)?;
    let game = number::<i64>(options, "game")?.ok_or_else(|| anyhow!("--game gerekir"))?;
    let place = region(
        options
            .get("region")
            .ok_or_else(|| anyhow!("--region gerekir"))?,
    )?;
    let name = options
        .get("type")
        .ok_or_else(|| anyhow!("--type gerekir"))?;
    let kind =
        read::find_kind(log.connection(), game, name)?.ok_or_else(|| anyhow!("tür yok: {name}"))?;
    let (from, to) = months(options)?.unwrap_or((0, u32::MAX));
    let rows = read::facility_history(log.connection(), game, place, kind)?;
    println!(
        "{:>4} {:>4} {:>4} {:>6} {:>5} {:>5} {:>7} {:>6} {:>6} {:>8} {:>7} {:>7} {:>10} {:>10} {:>8} {:>11} {:<16} {:<18}",
        "ay",
        "svy",
        "bğm",
        "yer",
        "iş",
        "işçi",
        "maaş",
        "prim",
        "fiyat",
        "stok",
        "üretim",
        "satış",
        "gelir",
        "kâr",
        "pay",
        "kasa",
        "kadro",
        "maaş kararı"
    );
    let shown = rows
        .iter()
        .filter(|r| (i64::from(from)..=i64::from(to)).contains(&r.month));
    for r in shown {
        println!(
            "{:>4} {:>4} {:>4} {:>6} {:>5} {:>5} {:>7} {:>6} {:>6} {:>8} {:>7} {:>7} {:>10} {:>10} {:>8} {:>11} {:<16} {:<18}",
            r.month,
            r.levels,
            r.independent,
            r.places,
            r.jobs,
            r.staff,
            r.wage,
            r.premium_bps,
            r.price,
            r.stock,
            r.produced,
            r.sold,
            r.sales,
            r.profit,
            r.payout,
            r.cash,
            r.decision,
            r.pay_decision
        );
    }
    println!("{} ay", rows.len());
    Ok(())
}

fn summary(db: &Path) -> Result<()> {
    let log = open(db)?;
    let conn = log.connection();
    println!("oyun  takım    dünya            ay  durum     olay  tesis satırı  başlangıç");
    let games = read::games(conn)?;
    for g in &games {
        println!(
            "{:>4}  {:<8} {:<14} {:>4}  {:<7} {:>7} {:>13}  {}",
            g.game,
            g.rules_set,
            g.world,
            g.months,
            g.status,
            g.events,
            g.facility_rows,
            g.started_at
        );
    }
    println!("\ntür                        toplam");
    for (kind, count) in read::kind_counts(conn, None)? {
        println!("{kind:<26} {count:>7}");
    }
    for g in &games {
        println!("\noyun {} ({}):", g.game, g.world);
        for (kind, count) in read::kind_counts(conn, Some(g.game))? {
            println!("  {kind:<26} {count:>7}");
        }
    }
    Ok(())
}
