//! Bir oyunu baştan oynatıp kaydeder. Geçmiş tutulmaz: yalnız önceki ayın
//! kaydı ve son dünya bellekte kalır.

use moneywar_companies::{
    CompanyRules, Kind, Simulation, events,
    trace::{Game, country_games, fnv1a, games},
};
use moneywar_society::Region;

use crate::{Log, LogError, facility_months};

const FOOD: &str = include_str!("../../moneywar-companies/scenarios/food.json");
const COUNTRY: &str = include_str!("../../moneywar-companies/scenarios/country.json");
/// FNV-1a 64'ün başlangıç değeri (`trace` ile aynı).
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// Bir kural takımı (`food` ya da `country`), kuralları ve oyunları.
#[derive(Debug)]
pub struct RuleSet {
    pub name: &'static str,
    pub json: &'static str,
    pub rules: CompanyRules,
    /// `food`: 10 senaryo + 40 geliştirme dünyası; `country`: 10 senaryo.
    pub games: Vec<Game>,
}

impl RuleSet {
    /// `food` ya da `country`.
    pub fn named(name: &str) -> Result<Self, LogError> {
        let (name, json, games) = match name {
            "food" => ("food", FOOD, games()?),
            "country" => ("country", COUNTRY, country_games()?),
            other => {
                return Err(LogError::Invalid(format!(
                    "senaryo {other} yok (food | country)"
                )));
            }
        };
        Ok(Self {
            name,
            json,
            rules: CompanyRules::from_json(json)?,
            games,
        })
    }

    /// Takımın `at`. oyununun kuralları: tohum kuralların tohumu + `at` (her oyun
    /// ayrı şans; ilk oyun bugünkü tohumla). Tohumsuz kurallar aynı kalır.
    pub fn seeded(&self, at: usize) -> CompanyRules {
        let base = self.rules.firms.as_ref().and_then(|f| f.tie_seed);
        match base {
            Some(seed) => {
                (self.rules.clone()).with_seed(seed.wrapping_add(u64::try_from(at).unwrap_or(0)))
            }
            None => self.rules.clone(),
        }
    }

    /// Kural JSON'unun FNV-1a 64 karması (onaltılık).
    pub fn hash(&self) -> String {
        format!("{:016x}", fnv1a(FNV_OFFSET, self.json.as_bytes()))
    }
}

/// Bir oyunun kimliği ve adları.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInfo {
    /// Yazıcı doldurur (oyunun saati değil).
    pub started_at: String,
    pub app_version: String,
    pub rules_set: String,
    /// Kural JSON'unun FNV-1a 64 karması (onaltılık).
    pub rules_hash: String,
    pub has_firms: bool,
    pub tie_seed: Option<u64>,
    /// Toplum senaryosu ya da geliştirme dünyası (`aging`, `dev-07-away`).
    pub world: String,
    pub months: u32,
    /// Tür numarası, tesis adı, mal adı.
    pub kinds: Vec<(Kind, String, String)>,
    /// Dış pazarların adları, numara sırasıyla.
    pub markets: Vec<String>,
}

impl GameInfo {
    /// Kural takımının `game` oyunu; adlar başlangıç dünyasının tesislerinden.
    pub fn new(
        set: &RuleSet,
        game: &Game,
        (simulation, months): (&Simulation, u32),
        started_at: &str,
    ) -> Self {
        let at = set
            .games
            .iter()
            .position(|g| g.name == game.name)
            .unwrap_or(0);
        let names = set.rules.names();
        let start = simulation.start();
        let mut kinds: Vec<Kind> = (Region::ALL.iter())
            .flat_map(|r| start.facilities(*r).iter().map(|p| p.kind))
            .collect();
        kinds.sort_unstable();
        kinds.dedup();
        let markets = set.rules.foreign.as_ref().map_or(0, |f| f.markets.len());
        Self {
            started_at: started_at.to_owned(),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            rules_set: set.name.to_owned(),
            rules_hash: set.hash(),
            has_firms: set.rules.firms.is_some(),
            tie_seed: set.seeded(at).firms.as_ref().and_then(|f| f.tie_seed),
            world: game.name.clone(),
            months,
            kinds: (kinds.into_iter())
                .map(|k| (k, names.facility(k).to_owned(), names.good(k).to_owned()))
                .collect(),
            markets: (0..markets).map(|p| names.market(p).to_owned()).collect(),
        }
    }
}

/// Kaydedilen oyun: numarası, olay ve tesis satırı sayıları.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recorded {
    pub game: i64,
    pub events: u64,
    pub facility_rows: u64,
}

/// Oyunu `info.months` ay oynatır ve her ayı tek işlemle yazar. Hata olursa
/// oyun `failed` olarak kapanır ve hata döner.
pub fn record_game(
    log: &mut Log,
    simulation: &Simulation,
    info: &GameInfo,
) -> Result<Recorded, LogError> {
    record_game_with(log, simulation, info, &mut || {})
}

/// `record_game` gibi; `after_month` her yazılan aydan sonra çağrılır (canlı
/// süreçte işlemciyi paylaşmak için bekleme buraya konur).
pub fn record_game_with(
    log: &mut Log,
    simulation: &Simulation,
    info: &GameInfo,
    after_month: &mut dyn FnMut(),
) -> Result<Recorded, LogError> {
    let game = log.start_game(info)?;
    let mut done = Recorded {
        game,
        events: 0,
        facility_rows: 0,
    };
    let result = play(log, simulation, (info.months, after_month), &mut done);
    log.finish_game(game, result.is_ok(), done.events)?;
    result.map(|()| done)
}

fn play(
    log: &mut Log,
    simulation: &Simulation,
    (months, after_month): (u32, &mut dyn FnMut()),
    done: &mut Recorded,
) -> Result<(), LogError> {
    let mut world = simulation.start();
    let mut prev = None;
    for _ in 0..months {
        let (next, report) = simulation.step(&world)?;
        let list = events(prev.as_ref(), &report)?;
        let rows = facility_months(&next, &report)?;
        log.write_month(done.game, &list, &rows)?;
        done.events += u64::try_from(list.len()).map_err(|_| LogError::Overflow)?;
        done.facility_rows += u64::try_from(rows.len()).map_err(|_| LogError::Overflow)?;
        world = next;
        prev = Some(report);
        after_month();
    }
    Ok(())
}
