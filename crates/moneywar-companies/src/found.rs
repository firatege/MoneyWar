//! Kapalı tesisin yeniden kurulması (Victoria 3'teki özel yapım gibi). Kurallar
//! koddan önce `docs/company-rivals-plan.md` ("Seviyeli tek tesis", 9. karar)
//! dosyasına yazıldı.
//!
//! Türü bölgede olan (kaynağı var ya da kaynak istemiyor) kapalı tesis, bir
//! büyüme adımı kadar seviyeyle yeniden kurulabilir. Kâr geçmişi olmadığı için
//! hesap bu ayın koşullarıyladır:
//!
//! - **Beklenen satış:** bölgenin alıcılarının (haneler ya da tesisler) bu
//!   maldan bu ay istediği ama yerelde alamadığı (dışarıdan aldığı ya da hiç
//!   alamadığı) miktar, `talep − satış`; ilk adımın üretebildiğiyle sınırlı.
//! - **Fiyat:** yeni tesisin koyacağı fiyat: birim maliyet (çekirdek kadronun
//!   bu satışa düşen maaşı dahil) + normal kâr payı. Pazar fiyatı kuralında
//!   tesis fiyat alıcıdır: fiyat (ve gelir) kapalı pazarın fiyatıdır; normal
//!   fiyat pazarın fiyatını aşıyorsa kurulmaz (aşağıdaki sınırın yerine).
//! - **Kâr:** satış × fiyat − açılan bütün işlerin maaşı (çekirdek kadro ve
//!   yukarı yuvarlanan işçiler dahil; hepsi dolu sayılır) − girdiler − dış
//!   girdi. Pozitif değilse kurulmaz.
//! - Yeni fiyat, malın bölgeye en ucuz varış fiyatından (başka bölgelerin açık
//!   üreticilerinden ya da yurt dışından, gümrük ve taşıma dahil) yüksekse
//!   kurulmaz: alıcılar bugün onu öder, ucuz alımı sürdürür. Mal hiçbir yerden
//!   gelmiyorsa sınır kapalı tesisin donmuş fiyatıdır (talep o fiyatla ölçüldü).
//! - Girdisi elde edilemeyen (yerel üreticisi kapalı, başka bölgeden ya da
//!   yurt dışından da gelemeyen) tür kurulmaz.
//!
//! Önce firmalar: yeniden kurma firmanın tekliflerinden biridir (`choose`);
//! geri ödemesi bu kârdan (firmanın verimiyle), yapım ayları dahil. Kârlı
//! göründüğü ay sayısı `found_wait_months`'a ulaşır ve hiçbir firma kurmazsa
//! bağımsızlar (ülkenin küçük sahipleri) kurar: para dışarıdan gelir. Bu, oyunda
//! kalan tek dış paradır. Kuranlar ilk adımın bedelini getirir: yapım
//! (iş yerleri × iş yeri değeri) ve açılış kasası (başlangıçtaki gibi
//! `start_cash_months` aylık maaş). Yeni seviyeler kuranındır.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    Build, Company, CompanyError, CompanyReport, Firm, FirmRules, Kind, Plant,
    company::{
        Founding, Local, PROFIT_MONTHS, Streaks, core_cost, jobs_for, normal_price, unit_cost,
    },
    growth,
    holdings::{Holdings, level_step},
    kinds::{Input, TypeRules, Types},
    math::{BPS, add, mul, ratio, share},
    setup::Rulebook,
    stake,
    trade::Freights,
    world::try_regions,
};

/// Bir yeniden kuruluş: kayıt. Para kuruştur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refound {
    /// Kuran firma; `None`: bağımsızlar (para dışarıdan gelir).
    pub firm: Option<usize>,
    /// Bölgenin sırası, tesisin bölgedeki sırası ve türü.
    pub region: usize,
    pub plant: usize,
    pub kind: Kind,
    /// İlk adımın seviyeleri ve iş yerleri.
    pub levels: u32,
    pub places: u64,
    /// Beklenen aylık satış, fiyat ve iş.
    pub sales: u64,
    pub price: u64,
    pub jobs: u64,
    /// Kuranın verimiyle beklenen aylık kâr.
    pub profit: u64,
    /// Yapım (iş yerleri × iş yeri değeri) ve açılış kasası.
    pub construction: u64,
    pub start_cash: u64,
    /// Kuranların getirdiği: yapım + açılış kasası.
    pub money: u64,
    /// Kârlı göründüğü aylar, bu ay dahil.
    pub waited: u32,
}

/// Kapalı tesisin bu ay gördüğü: alıcılarının talebi ve aldığı (yerelde),
/// verim ve bölgenin koşulları. `inputs`, türün girdileri ve her birinin yerel
/// üreticisinin fiyatıdır; girdi bölgeye ulaşamıyorsa `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Seen {
    pub demand: u64,
    pub sold: u64,
    pub harvest_bps: u64,
    /// Bir işin maaşı: genel maaş, türün iş karışımıyla (`Skills::labor_wage`).
    pub wage: u64,
    pub place_value: u64,
    pub outside_cost: u64,
    pub inputs: Vec<(Input, Option<u64>)>,
    /// Aynı malın başka bölgelerden ya da yurt dışından en ucuz varış fiyatı
    /// (gelemiyorsa `None`).
    pub import_price: Option<u64>,
}

/// İlk adım ve bu ayın koşullarıyla beklenen ayı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Prospect {
    pub levels: u32,
    pub places: u64,
    pub sales: u64,
    pub price: u64,
    pub jobs: u64,
    pub harvest_bps: u64,
    /// Açılan bütün işlerin maaşı ve satışa yeten girdi mallarının bedeli.
    pub wages: u64,
    pub materials: u64,
    /// Dış girdinin normal birim bedeli ve tesisin kendi bedeli (normale göre).
    pub outside_cost: u64,
    pub base_input_bps: u32,
    pub construction: u64,
    pub start_cash: u64,
}

impl Prospect {
    /// Kuranların getirdiği para.
    pub(crate) fn money(&self) -> Result<u64, CompanyError> {
        add(self.construction, self.start_cash)
    }

    /// Ödenen dış girdi bedeli `paid_bps` iken (normale göre) aylık kâr.
    pub(crate) fn profit(&self, paid_bps: u32) -> Result<i128, CompanyError> {
        let outside = mul(self.sales, share(self.outside_cost, paid_bps)?)?;
        let income = i128::from(mul(self.sales, self.price)?);
        let costs = i128::from(self.wages) + i128::from(self.materials) + i128::from(outside);
        Ok(income - costs)
    }
}

/// Bölge başına, tesis sırasıyla; yeniden kurulamayan tesiste `None`.
pub(crate) type Prospects = [Vec<Option<Prospect>>; Region::COUNT];

/// İlk adımın seviyeleri: bir büyüme adımı (`step`); o adımın iş yerleri
/// beklenen dolulukta çekirdek kadroyla bir yapanı tutamıyorsa tutan en küçük
/// seviye sayısı. Tek seviyesi çekirdek kadrodan küçük tesis (ağaçta çoğu
/// tür) bir seviyeyle hiçbir şey yapamaz; Victoria 3'te de yeni binanın ilk
/// seviyesi çalışan bir binadır.
pub(crate) fn first_levels(
    level_places: u64,
    fill_bps: u64,
    core_crew: u64,
    step: u64,
) -> Result<u64, CompanyError> {
    if level_places == 0 || fill_bps == 0 {
        return Err(CompanyError::Inconsistent(
            "seviye boyu ya da doluluk sıfır",
        ));
    }
    let places = mul(add(core_crew, 1)?, u64::from(BPS))?.div_ceil(fill_bps);
    Ok(step.max(places.div_ceil(level_places)))
}

/// Kapalı tesisin ilk adımı kârlıysa hesabı. `is_present`: tür bölgede var mı.
pub(crate) fn prospect(
    plant: &Plant,
    seen: &Seen,
    rules: &TypeRules,
    is_present: bool,
) -> Result<Option<Prospect>, CompanyError> {
    let c = &plant.company;
    let is_free = c.is_closed() && c.grant.is_none() && c.founding.is_none();
    let inputs: Option<Vec<(Input, u64)>> = (seen.inputs.iter())
        .map(|(input, price)| price.map(|price| (*input, price)))
        .collect();
    let (Some(inputs), true) = (inputs, is_free && is_present) else {
        return Ok(None);
    };
    let fill = c.expected_fill_bps;
    let step = level_step(0, rules.capacity_step_bps)?;
    let levels = first_levels(c.level_places, fill, rules.core_crew, step)?;
    let places = mul(levels, c.level_places)?;
    let makers = ratio(places, fill, u64::from(BPS))?.saturating_sub(rules.core_crew);
    let can_make = ratio(
        mul(makers, rules.output_per_worker)?,
        seen.harvest_bps,
        u64::from(BPS),
    )?;
    let sales = seen.demand.saturating_sub(seen.sold).min(can_make);
    if sales == 0 {
        return Ok(None);
    }
    let output = mul(rules.output_per_worker, seen.harvest_bps)?;
    let needed = mul(sales, u64::from(BPS))?.div_ceil(output);
    let jobs = jobs_for(add(needed, rules.core_crew)?, fill)?.min(places);
    let priced = share(seen.outside_cost, plant.base_input_bps)?;
    let input_cost =
        (inputs.iter()).try_fold(priced, |sum, (input, price)| add(sum, input.scale(*price)?))?;
    let cost = add(
        unit_cost(seen.wage, input_cost, seen.harvest_bps, rules)?,
        core_cost(seen.wage, sales, rules)?,
    )?;
    let materials = (inputs.iter()).try_fold(0, |sum, (input, price)| {
        add(sum, mul(input.scale(sales)?, *price)?)
    })?;
    let wages = mul(jobs, seen.wage)?;
    let normal = normal_price(cost, rules)?;
    // Pazar fiyatı kuralında yeni tesis fiyat alıcıdır: geliri ve ilk fiyatı
    // pazarın fiyatıdır; pazar normal fiyatını karşılamıyorsa kurulmaz.
    let (price, limit) = match rules.market_price {
        Some(_) => (c.price, c.price),
        None => (normal, seen.import_price.unwrap_or(c.price)),
    };
    let found = Prospect {
        levels: u32::try_from(levels).map_err(|_| CompanyError::Overflow)?,
        places,
        sales,
        price,
        jobs,
        harvest_bps: seen.harvest_bps,
        wages,
        materials,
        outside_cost: seen.outside_cost,
        base_input_bps: plant.base_input_bps,
        construction: mul(places, seen.place_value)?,
        start_cash: mul(wages, u64::from(rules.start_cash_months))?,
    };
    // Alıcılar bugün malın varış fiyatını öder; daha ucuza gelen malı ucuz alım
    // olarak almaya devam eder. Hiçbir yerden gelmiyorsa talep kapalı tesisin
    // donmuş fiyatıyla ölçüldü; daha pahalı satacak tesis onu bekleyemez.
    // Pazar fiyatı kuralında sınır pazarın fiyatıdır (varışlar bazındadır).
    let is_affordable = normal <= limit;
    Ok((is_affordable && found.profit(plant.base_input_bps)? > 0).then_some(found))
}

/// Bütün seviyeleri firmanın olunca ödenen dış girdi bedeli (normale göre).
fn paid_bps(
    found: &Prospect,
    firm: Option<usize>,
    efficiency: &[u32],
) -> Result<u32, CompanyError> {
    Holdings::closed()
        .grown(firm, found.levels)?
        .blended_bps(found.base_input_bps, efficiency)
}

/// Firmanın bir kapalı tesisi yeniden kurma teklifi: bedel kuranların getirdiği
/// para, kazanç firmanın verimiyle beklenen kâr; geri ödeme sınırları
/// kurdurmanınkiyle aynı (yapım ayları dahil).
fn offer(
    (firm, region, at, kind): (usize, usize, usize, Kind),
    found: &Prospect,
    (firms, deals, build_months): growth::Rules,
) -> Result<Option<Build>, CompanyError> {
    let paid = paid_bps(found, Some(firm), &firms.input_bps)?;
    let Some(gain) = u64::try_from(found.profit(paid)?).ok().filter(|g| *g > 0) else {
        return Ok(None);
    };
    let cost = found.money()?;
    let bad = share(gain, deals.bad_demand_bps)?;
    let (normal, worst) = firms.limits(deals, firm);
    let limits = (
        stake::payback(cost, gain, build_months, normal),
        stake::payback(cost, bad, build_months, worst),
    );
    let (Some(payback), Some(_)) = limits else {
        return Ok(None);
    };
    Ok(Some(Build {
        firm,
        region,
        plant: at,
        kind,
        levels: found.levels,
        places: found.places,
        cost,
        gain,
        payback,
    }))
}

/// Bütün firmaların bu ayki yeniden kurma teklifleri (kasası yetenler).
pub(crate) fn offers(
    firms: &[Firm],
    (prospects, locals): (&Prospects, &[Local; Region::COUNT]),
    rules: growth::Rules,
) -> Result<Vec<Build>, CompanyError> {
    let mut found = Vec::new();
    for (firm, state) in firms.iter().enumerate() {
        for region in 0..Region::COUNT {
            let plants = locals[region].facilities().zip(&prospects[region]);
            for (at, (plant, prospect)) in plants.enumerate() {
                let Some(prospect) = prospect else {
                    continue;
                };
                let place = (firm, region, at, plant.kind);
                let offer = offer(place, prospect, rules)?;
                let spend = rules.0.spendable(firm, state.fund);
                found.extend(offer.filter(|offer| offer.cost <= spend));
            }
        }
    }
    Ok(found)
}

/// Bu ay kurulan kapalı tesis: fiyatı yeni tesisin fiyatı, beklentileri bu ayın
/// koşulları, kâr geçmişi ve sayaçları sıfır; ilk adım gelecek ay başlar.
fn founded(
    company: &Company,
    found: &Prospect,
    firm: Option<usize>,
) -> Result<Company, CompanyError> {
    Ok(Company {
        price: found.price,
        expected_demand: found.sales,
        expected_yield_bps: found.harvest_bps,
        premium_bps: 0,
        profits: [0; PROFIT_MONTHS],
        streaks: Streaks::default(),
        founding: Some(Founding {
            places: found.places,
            money: found.money()?,
            firm,
        }),
        ..company.clone()
    })
}

/// Bekleme sayaçları ve kuruluşlar: kârlı görünen kapalı tesisin sayacı artar,
/// görünmeyeninki sıfırlanır. Firmanın seçilen teklifi (`taken`) tesisi kurar;
/// yoksa sayaç `wait`'e ulaşınca bağımsızlar kurar. Kayıtlar bölge ve tesis
/// sırasıyla.
pub(crate) fn settle(
    locals: [Local; Region::COUNT],
    prospects: &Prospects,
    taken: &[Build],
    (efficiency, wait): (&[u32], u32),
) -> Result<([Local; Region::COUNT], Vec<Refound>), CompanyError> {
    let mut records = Vec::new();
    let mut regions = locals.into_iter().zip(prospects).enumerate();
    let locals = try_regions(|_| {
        let (region, (local, prospects)) =
            (regions.next()).ok_or(CompanyError::Inconsistent("bölge sayısı"))?;
        if local.facilities().count() != prospects.len() {
            return Err(CompanyError::Inconsistent("tesis ve hesap sayısı farklı"));
        }
        let mut plants = Vec::new();
        for (at, (plant, prospect)) in local.facilities().zip(prospects).enumerate() {
            let firm = (taken.iter())
                .find(|b| (b.region, b.plant) == (region, at))
                .map(|b| b.firm);
            let (company, record) =
                waited(&plant.company, prospect.as_ref(), firm, (efficiency, wait))?;
            records.extend(record.map(|r| Refound {
                region,
                plant: at,
                kind: plant.kind,
                ..r
            }));
            plants.push(Plant {
                company,
                ..plant.clone()
            });
        }
        local.with_facilities(plants)
    })?;
    Ok((locals, records))
}

/// Bir tesisin sayacı ve (kurulduysa) kaydı; bölge, sıra ve tür sonra yazılır.
fn waited(
    company: &Company,
    prospect: Option<&Prospect>,
    firm: Option<usize>,
    (efficiency, wait): (&[u32], u32),
) -> Result<(Company, Option<Refound>), CompanyError> {
    let Some(found) = prospect else {
        let streaks = Streaks {
            waiting: 0,
            ..company.streaks
        };
        return Ok((
            Company {
                streaks,
                ..company.clone()
            },
            None,
        ));
    };
    let months = company.streaks.waiting.saturating_add(1);
    if firm.is_none() && months < wait {
        let streaks = Streaks {
            waiting: months,
            ..company.streaks
        };
        return Ok((
            Company {
                streaks,
                ..company.clone()
            },
            None,
        ));
    }
    let profit = found.profit(paid_bps(found, firm, efficiency)?)?;
    let record = Refound {
        firm,
        region: 0,
        plant: 0,
        kind: Kind::FOOD,
        levels: found.levels,
        places: found.places,
        sales: found.sales,
        price: found.price,
        jobs: found.jobs,
        profit: u64::try_from(profit).map_err(|_| CompanyError::Inconsistent("zararlı kuruluş"))?,
        construction: found.construction,
        start_cash: found.start_cash,
        money: found.money()?,
        waited: months,
    };
    Ok((founded(company, found, firm)?, Some(record)))
}

/// Bölge başına, tesis sırasıyla: kapalı tesisin bu ay gördüğü (açık tesiste
/// `None`).
pub(crate) type Seens = [Vec<Option<Seen>>; Region::COUNT];

/// Bölgenin kararın baktığı ay sonu durumu ve koşulları.
pub(crate) struct Area<'a> {
    pub local: &'a Local,
    pub reports: &'a [CompanyReport],
    pub rules: &'a Rulebook,
    /// Bölgenin bu ayki diğer genel maaşı, iş yeri değeri ve tür başına dış
    /// girdi bedeli.
    pub wage: u64,
    pub place_value: u64,
    pub outside_costs: &'a [u64],
}

/// Mal başına (tür numarasıyla) bu ay bölgelere yurt dışından en ucuz varış;
/// dış ticaret yoksa boş.
pub(crate) type Abroad = [[Option<u64>; Region::COUNT]];

/// Bu ayın kapalı tesislerinin gördükleri. Girdinin fiyatı, yerel üreticisi
/// açıksa (ya da kuruluyorsa) onun fiyatı, ticaret açıksa açık üreticisi olan
/// başka bölgelerden varış fiyatı (fiyat + taşıma) ve yurt dışından varış
/// fiyatı (`abroad`); en ucuzu. Hiçbiri yoksa girdi bölgeye ulaşamaz.
pub(crate) fn seens(
    areas: &[Area; Region::COUNT],
    types: &Types,
    (freights, abroad): (&[Freights], &Abroad),
) -> Result<Seens, CompanyError> {
    let arrival = |good: Kind, to: usize| -> Result<Option<u64>, CompanyError> {
        let home = input_price(areas, freights, good, to)?;
        let outside = abroad.get(good.index()).and_then(|a| a[to]);
        Ok(match (home, outside) {
            (Some(h), Some(o)) => Some(h.min(o)),
            (h, o) => h.or(o),
        })
    };
    try_regions(|region| {
        let i = region.index();
        let area = &areas[i];
        if area.reports.len() != area.local.facilities().count() {
            return Err(CompanyError::Inconsistent("tesis kaydı sayısı farklı"));
        }
        (area.local.facilities().zip(area.reports))
            .map(|(plant, r)| {
                if !plant.company.is_closed() {
                    return Ok(None);
                }
                let inputs = (types.get(plant.kind)?.inputs.iter())
                    .map(|input| Ok((*input, arrival(input.good, i)?)))
                    .collect::<Result<Vec<_>, CompanyError>>()?;
                let outside_cost = (area.outside_costs.get(plant.kind.index()).copied())
                    .ok_or(CompanyError::Inconsistent("türün dış girdi bedeli yok"))?;
                // Bir işin maaşı türün iş karışımıyla; nitelikli maaşlar
                // tesisin bu ayki kaydından (karışımsız türde `area.wage`).
                let skills = area.rules.of(plant.kind)?.skills;
                Ok(Some(Seen {
                    demand: r.demand,
                    sold: r.sold,
                    harvest_bps: r.harvest_bps,
                    wage: skills.labor_wage(area.wage, r.skilled_wages)?,
                    place_value: area.place_value,
                    outside_cost,
                    inputs,
                    import_price: arrival(plant.kind, i)?,
                }))
            })
            .collect()
    })
}

/// Malın `to` bölgesine en ucuz geliş fiyatı (yukarıya bakın). Kapalı
/// tesisin kendi malı için yalnız dışarıdan gelişi verir (yerel tesis kapalı).
fn input_price(
    areas: &[Area; Region::COUNT],
    freights: &[Freights],
    good: Kind,
    to: usize,
) -> Result<Option<u64>, CompanyError> {
    let route = freights.get(good.index());
    let mut best = None;
    for (from, area) in areas.iter().enumerate() {
        let maker =
            (area.local.of(good)).ok_or(CompanyError::Inconsistent("girdinin üreticisi yok"))?;
        let c = &maker.company;
        let price = if from == to {
            (!c.is_closed() || c.founding.is_some()).then_some(c.price)
        } else {
            let freight = route.and_then(|f| f[from][to]);
            match freight {
                Some(freight) if c.capacity > 0 => Some(add(c.price, freight)?),
                _ => None,
            }
        };
        best = match (best, price) {
            (Some(b), Some(p)) => Some(p.min(b)),
            (b, p) => b.or(p),
        };
    }
    Ok(best)
}

/// Kapalı tesislerin ilk adım hesapları (`prospect`).
pub(crate) fn prospects(
    areas: &[Area; Region::COUNT],
    seens: &Seens,
    types: &Types,
) -> Result<Prospects, CompanyError> {
    try_regions(|region| {
        let i = region.index();
        (areas[i].local.facilities().zip(&seens[i]))
            .map(|(plant, seen)| {
                let Some(seen) = seen else {
                    return Ok(None);
                };
                let present = types.get(plant.kind)?.is_present(region);
                prospect(plant, seen, areas[i].rules.of(plant.kind)?, present)
            })
            .collect()
    })
}

/// Kuruluşları karar kodunu kullanmadan yeniden kurar: kurulan tesis kapalıydı
/// ve türü bölgedeydi; ilk adım, satış, iş, fiyat, kâr ve para bu ayın
/// gördüklerinden yeniden hesaplanır (u128); kâr pozitif; firma kuruluşunda
/// geri ödeme sınırlar içinde ve kasa yetiyordu, bağımsız kuruluşta bekleme
/// doldu; tesise yazılan kuruluş tam bu. Kurulmayan tesiste kuruluş yazılmadı.
pub(crate) fn check(
    (before, after): (&[Local; Region::COUNT], &[Local; Region::COUNT]),
    (seens, types, rules): (&Seens, &Types, &[Rulebook; Region::COUNT]),
    (firms, records): (&[Firm], &[Refound]),
    (firm_rules, wait): (Option<&FirmRules>, u32),
    month: u32,
) -> Result<(), CompanyError> {
    let fair = records.iter().all(|record| {
        let region = Region::ALL.get(record.region).copied();
        let (Some(region), Some(old), Some(new)) = (
            region,
            before
                .get(record.region)
                .and_then(|l| l.facility(record.plant)),
            after
                .get(record.region)
                .and_then(|l| l.facility(record.plant)),
        ) else {
            return false;
        };
        let seen = seens[record.region].get(record.plant).cloned().flatten();
        let (Some(seen), Ok(t), Ok(own)) =
            (seen, types.get(old.kind), rules[record.region].of(old.kind))
        else {
            return false;
        };
        let rebuilt = rebuilt(old, &seen, own, (record.firm, firm_rules)).map(|r| Refound {
            region: record.region,
            plant: record.plant,
            waited: record.waited,
            ..r
        });
        t.is_present(region)
            && record.kind == old.kind
            && rebuilt.as_ref() == Some(record)
            && is_allowed(record, old, (firms, firm_rules, own.build_months), wait)
            && new.company.founding
                == Some(Founding {
                    places: record.places,
                    money: record.money,
                    firm: record.firm,
                })
            && (new.company.price, new.company.expected_demand) == (record.price, record.sales)
    });
    let quiet = (0..Region::COUNT).all(|r| {
        let pairs = before[r]
            .facilities()
            .zip(after[r].facilities())
            .enumerate();
        before[r].facilities().count() == after[r].facilities().count()
            && pairs.into_iter().all(|(at, (old, new))| {
                let is_founded = records.iter().any(|d| (d.region, d.plant) == (r, at));
                is_founded || new.company.founding == old.company.founding
            })
    });
    if fair && quiet {
        Ok(())
    } else {
        Err(CompanyError::BooksBroken {
            region: "firmalar",
            month,
            book: "yeniden kuruluş",
        })
    }
}

/// Firma kuruluşunda geri ödeme ve kasa; bağımsız kuruluşta bekleme.
fn is_allowed(
    record: &Refound,
    old: &Plant,
    (firms, firm_rules, build_months): (&[Firm], Option<&FirmRules>, u32),
    wait: u32,
) -> bool {
    let waited = old.company.streaks.waiting.saturating_add(1) == record.waited;
    let Some(firm) = record.firm else {
        return waited && record.waited >= wait;
    };
    let (Some(state), Some(rules), Some(deals)) = (
        firms.get(firm),
        firm_rules,
        firm_rules.and_then(|rules| rules.deals.as_ref()),
    ) else {
        return false;
    };
    let (normal, worst) = rules.limits(deals, firm);
    let gain = u128::from(record.profit);
    let bad = gain * u128::from(deals.bad_demand_bps) / u128::from(BPS);
    let months = |gain: u128| {
        (gain > 0).then(|| u128::from(record.money).div_ceil(gain) + u128::from(build_months))
    };
    waited
        && record.money <= rules.spendable(firm, state.fund)
        && months(gain).is_some_and(|m| m <= u128::from(normal))
        && months(bad).is_some_and(|m| m <= u128::from(worst))
}

/// Kaydın, `prospect` kullanılmadan yeniden hesaplanışı (bekleme kayıttan).
fn rebuilt(
    old: &Plant,
    seen: &Seen,
    own: &TypeRules,
    (firm, firm_rules): (Option<usize>, Option<&FirmRules>),
) -> Option<Refound> {
    let w = u128::from;
    let full = w(u64::from(BPS));
    let c = &old.company;
    let is_free = c.capacity == 0 && c.project.is_none() && c.grant.is_none();
    if c.level_places == 0 || c.expected_fill_bps == 0 {
        return None;
    }
    // İlk adım: bir seviye (adımın en küçüğü) ya da çekirdek kadro + bir yapanı
    // tutan en küçük seviye sayısı; yeniden yazıldı.
    let least = ((w(own.core_crew) + 1) * full).div_ceil(w(c.expected_fill_bps));
    let levels = least.div_ceil(w(c.level_places)).max(1);
    let places = levels * w(c.level_places);
    let staff = places * w(c.expected_fill_bps) / full;
    let makers = staff.saturating_sub(w(own.core_crew));
    let can_make = makers * w(own.output_per_worker) * w(seen.harvest_bps) / full;
    let sales = w(seen.demand.saturating_sub(seen.sold)).min(can_make);
    let output = w(own.output_per_worker) * w(seen.harvest_bps);
    if !is_free || sales == 0 || output == 0 || c.expected_fill_bps == 0 {
        return None;
    }
    let needed = (sales * full).div_ceil(output) + w(own.core_crew);
    let jobs = (needed * full).div_ceil(w(c.expected_fill_bps)).min(places);
    let base = w(u64::from(old.base_input_bps));
    let scaled = |amount: u64, value: u128| (w(amount) * value).div_ceil(full);
    let mut unit_inputs = w(seen.outside_cost) * base / full;
    let mut materials = 0;
    for (input, price) in &seen.inputs {
        let price = w((*price)?);
        unit_inputs += scaled(input.amount_bps, price);
        materials += scaled(input.amount_bps, sales) * price;
    }
    let labor = (w(seen.wage) * full).div_ceil(output);
    let core = (w(seen.wage) * w(own.core_crew)).div_ceil(sales);
    let cost = labor + unit_inputs + core;
    let normal = cost + cost * w(u64::from(own.normal_margin_bps)) / full;
    let (price, limit) = if own.market_price.is_some() {
        (w(c.price), w(c.price))
    } else {
        (normal, w(seen.import_price.unwrap_or(c.price)))
    };
    if normal > limit {
        return None;
    }
    let efficiency = firm.map_or(Some(full), |f| {
        let rules = firm_rules?;
        rules.input_bps.get(f).map(|e| w(u64::from(*e)))
    })?;
    let paid = (base * efficiency).div_ceil(full);
    let outside = sales * (w(seen.outside_cost) * paid / full);
    let wages = jobs * w(seen.wage);
    let profit =
        i128::try_from(sales * price).ok()? - i128::try_from(wages + materials + outside).ok()?;
    let construction = places * w(seen.place_value);
    let start_cash = wages * w(u64::from(own.start_cash_months));
    let n = |v: u128| u64::try_from(v).ok();
    Some(Refound {
        firm,
        region: 0,
        plant: 0,
        kind: old.kind,
        levels: u32::try_from(levels).ok()?,
        places: n(places)?,
        sales: n(sales)?,
        price: n(price)?,
        jobs: n(jobs)?,
        profit: u64::try_from(profit).ok().filter(|p| *p > 0)?,
        construction: n(construction)?,
        start_cash: n(start_cash)?,
        money: n(construction + start_cash)?,
        waited: 0,
    })
}

#[cfg(test)]
mod tests;
