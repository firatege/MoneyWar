//! Oyun kaydının olayları: ardışık iki aylık kayıttan saf olarak türetilir.
//!
//! Dosya, ağ ve saat yok; aynı kayıtlar her zaman aynı listeyi aynı sırayla
//! verir. Sıra: firmaların işleri (alım, kurdurma, yeniden kuruluş), bölge
//! sırasıyla tesisler (bölgedeki sırayla), yurt içi gönderiler, dış ticaret ve
//! hazine, en son firmaların kâr payları. Para kuruştur.
//!
//! Reddedilen teklifler ve çözülemeyen eşitlikler hamle değildir, yazılmaz.
//! Tasarım ve olay tablosu: `docs/live-and-logging-plan.md`, 4. bölüm.

use moneywar_society::Region;
use serde::Serialize;

use crate::{
    CompanyError, CompanyReport, Decision, Direction, FacilityReport, Kind, MonthReport,
    PayDecision, RouteKind, TradeReason,
};

/// Hamleyi yapan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    /// Numarası listedeki sırası olan firma.
    Firm(usize),
    /// Bağımsız sahipler (tesisin kendi kasası ya da dışarıdan gelen para).
    Independent,
    /// Devlet: dış ticaret ofisi ve hazine.
    State,
    /// Tesisin yönetimi: kadro, maaş, fiyat, kapanma.
    Facility,
}

impl Actor {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Firm(_) => "firm",
            Self::Independent => "independent",
            Self::State => "state",
            Self::Facility => "facility",
        }
    }

    /// Firmanın numarası; diğerlerinde `None`.
    pub const fn id(self) -> Option<usize> {
        match self {
            Self::Firm(id) => Some(id),
            Self::Independent | Self::State | Self::Facility => None,
        }
    }
}

/// Parası ödeyen: firma ya da bağımsızlar.
const fn payer(firm: Option<usize>) -> Actor {
    match firm {
        Some(id) => Actor::Firm(id),
        None => Actor::Independent,
    }
}

macro_rules! kinds {
    ($($name:ident => $code:literal,)*) => {
        /// Olayın türü.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
        pub enum EventKind { $($name,)* }

        impl EventKind {
            /// Bütün türler, tanım sırasıyla.
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            /// Veritabanında ve süzgeçte kullanılan ad.
            pub const fn code(self) -> &'static str {
                match self { $(Self::$name => $code,)* }
            }
        }
    };
}

kinds! {
    FirmPurchase => "firm.purchase",
    FirmBuild => "firm.build",
    Refound => "facility.refound",
    Founded => "facility.founded",
    Grow => "facility.grow",
    GrantReturn => "firm.grant_return",
    Decision => "facility.decision",
    InputLimited => "facility.input_limited",
    Idle => "facility.idle",
    Close => "facility.close",
    Hire => "facility.hire",
    Fire => "facility.fire",
    Stop => "facility.stop",
    PayRaise => "facility.pay_raise",
    PayCut => "facility.pay_cut",
    PayRestore => "facility.pay_restore",
    Price => "facility.price",
    MarketPrice => "market.price",
    Shortage => "facility.shortage",
    Shrink => "facility.shrink",
    Scrap => "facility.scrap",
    Dividend => "facility.dividend",
    DividendWithheld => "facility.dividend_withheld",
    Shipment => "trade.shipment",
    Import => "foreign.import",
    Export => "foreign.export",
    Treasury => "state.treasury",
    DividendTax => "state.tax",
    TariffChange => "state.tariff",
    StateSpend => "state.spend",
    StateSchool => "state.school",
    ExportPremium => "state.premium",
    StateBuy => "state.buy",
    StateTender => "state.tender",
    StateBuild => "state.build",
    StateSell => "state.sell",
    PlantIncome => "state.plant_income",
    FirmDividend => "firm.dividend",
    FirmToOwner => "firm.to_owner",
}

/// Bir hamle. Sayıların anlamı türe göredir (`docs/live-and-logging-plan.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Event {
    pub month: u32,
    pub kind: EventKind,
    pub actor: Actor,
    /// Tesisin bölgesi (`Region::index`); ticarette varış bölgesi.
    pub region: Option<usize>,
    /// Ticarette diğer uç: yurt içinde çıkış bölgesi, dış ticarette kapı.
    pub other_region: Option<usize>,
    /// Tesisin türü ve olaydaki mal (malı üreten türün numarası).
    pub facility: Option<Kind>,
    pub good: Option<Kind>,
    /// Dış pazarın numarası.
    pub partner: Option<usize>,
    /// Oyunun verdiği neden kodu ve (karar değişiminde) önceki kod.
    pub reason: Option<&'static str>,
    pub previous: Option<&'static str>,
    pub amount: Option<i64>,
    pub units: Option<i64>,
    pub price: Option<i64>,
    /// Birim taşıma (yurt içi) ya da birim gümrük (dış ticaret), birim maliyet
    /// (fiyat), açılış kasası (firma).
    pub extra: Option<i64>,
    pub before: Option<i64>,
    pub after: Option<i64>,
}

impl Event {
    const fn new(month: u32, kind: EventKind, actor: Actor) -> Self {
        Self {
            month,
            kind,
            actor,
            region: None,
            other_region: None,
            facility: None,
            good: None,
            partner: None,
            reason: None,
            previous: None,
            amount: None,
            units: None,
            price: None,
            extra: None,
            before: None,
            after: None,
        }
    }
}

/// Sayı veritabanının tam sayısına sığmalı.
fn int<T: TryInto<i64>>(value: T) -> Result<i64, CompanyError> {
    value.try_into().map_err(|_| CompanyError::Overflow)
}

fn some<T: TryInto<i64>>(value: T) -> Result<Option<i64>, CompanyError> {
    int(value).map(Some)
}

/// `units × price`.
fn times(units: u64, price: u64) -> Result<Option<i64>, CompanyError> {
    some(units.checked_mul(price).ok_or(CompanyError::Overflow)?)
}

pub const fn decision_code(decision: Decision) -> &'static str {
    match decision {
        Decision::Steady => "steady",
        Decision::NoWorkers => "no_workers",
        Decision::Waiting => "waiting",
        Decision::Hiring => "hiring",
        Decision::Cutting => "cutting",
        Decision::NoMaterials => "no_materials",
        Decision::NotProfitable => "not_profitable",
        Decision::SavingCash => "saving_cash",
        Decision::NoPlaces => "no_places",
        Decision::CuttingLosses => "cutting_losses",
        Decision::BelowCost => "below_cost",
        Decision::CashLimit => "cash_limit",
        Decision::Idle => "idle",
        Decision::InputLimited => "input_limited",
        Decision::Closed => "closed",
    }
}

pub const fn pay_code(decision: PayDecision) -> &'static str {
    match decision {
        PayDecision::Steady => "steady",
        PayDecision::Waiting => "waiting",
        PayDecision::Raised => "raised",
        PayDecision::Lowered => "lowered",
        PayDecision::LoweredForLosses => "lowered_for_losses",
        PayDecision::Restored => "restored",
        PayDecision::NotProfitable => "not_profitable",
        PayDecision::ShortOfCash => "short_of_cash",
        PayDecision::PriceTooLow => "price_too_low",
        PayDecision::AtLimit => "at_limit",
    }
}

const fn trade_code(reason: TradeReason) -> &'static str {
    match reason {
        TradeReason::Local => "local",
        TradeReason::CheaperOutside => "cheaper_outside",
        TradeReason::Shortage => "shortage",
        TradeReason::TransportTooDear => "transport_too_dear",
        TradeReason::NoSurplus => "no_surplus",
        TradeReason::NoCash => "no_cash",
        TradeReason::TooSmall => "too_small",
        TradeReason::NoTrade => "no_trade",
    }
}

const fn route_code(kind: RouteKind) -> &'static str {
    match kind {
        RouteKind::Cheap => "cheap",
        RouteKind::Shortage => "shortage",
    }
}

/// Ayın bütün olayları. `prev` önceki ayın kaydıdır (ilk ayda `None`): karar
/// değişimleri ona göre yazılır.
///
/// # Errors
///
/// Bir sayı 64 bitlik işaretli tam sayıya sığmazsa ya da bir gönderinin alan
/// tesisi kayıtta yoksa.
pub fn events(
    prev: Option<&MonthReport>,
    report: &MonthReport,
) -> Result<Vec<Event>, CompanyError> {
    let month = report.society.month;
    let mut out = deals(month, report)?;
    for region in Region::ALL {
        let r = region.index();
        for facility in &report.facilities[r] {
            let before =
                prev.and_then(|p| p.facilities[r].iter().find(|f| f.kind == facility.kind));
            let at = Place {
                month,
                region: r,
                kind: facility.kind,
            };
            let priced = report.prices.is_empty();
            out.extend(at.facility(facility, (before.map(|f| &f.company), priced))?);
        }
    }
    out.extend(markets(month, report)?);
    out.extend(shipments(month, report)?);
    out.extend(foreign(month, report)?);
    out.extend(state(month, report)?);
    out.extend(firms(month, report)?);
    Ok(out)
}

/// Firmaların ve bağımsızların anlaşmaları, kayıttaki sırayla.
fn deals(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let mut out = Vec::new();
    for p in &report.purchases {
        out.push(Event {
            region: Some(p.region),
            facility: Some(p.kind),
            good: Some(p.kind),
            amount: some(p.price)?,
            units: some(p.levels)?,
            price: some(p.gain)?,
            extra: some(p.payback)?,
            before: some(p.worth)?,
            after: some(p.total)?,
            ..Event::new(month, EventKind::FirmPurchase, Actor::Firm(p.firm))
        });
    }
    for b in &report.builds {
        out.push(Event {
            region: Some(b.region),
            facility: Some(b.kind),
            good: Some(b.kind),
            amount: some(b.cost)?,
            units: some(b.places)?,
            price: some(b.gain)?,
            extra: some(b.payback)?,
            after: some(b.levels)?,
            ..Event::new(month, EventKind::FirmBuild, Actor::Firm(b.firm))
        });
    }
    for f in &report.refounds {
        out.push(Event {
            region: Some(f.region),
            facility: Some(f.kind),
            good: Some(f.kind),
            amount: some(f.money)?,
            units: some(f.places)?,
            price: some(f.price)?,
            extra: some(f.profit)?,
            before: some(f.waited)?,
            after: some(f.levels)?,
            ..Event::new(month, EventKind::Refound, payer(f.firm))
        });
    }
    Ok(out)
}

/// Pazar fiyatı değişen bölge × mallar: önceki ve yeni fiyat, baz (`extra`),
/// arz (`units`) ve talep (`amount`).
fn markets(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let moved = report.prices.iter().filter(|p| p.next_price != p.price);
    moved
        .map(|p| {
            Ok(Event {
                region: Some(p.region),
                facility: Some(p.good),
                good: Some(p.good),
                amount: some(p.demand)?,
                units: some(p.supply)?,
                price: some(p.target)?,
                extra: some(p.base)?,
                before: some(p.price)?,
                after: some(p.next_price)?,
                ..Event::new(month, EventKind::MarketPrice, Actor::Facility)
            })
        })
        .collect()
}

/// Bir tesisin bir ayı.
#[derive(Debug, Clone, Copy)]
struct Place {
    month: u32,
    region: usize,
    kind: Kind,
}

impl Place {
    fn event(self, kind: EventKind, actor: Actor) -> Event {
        Event {
            region: Some(self.region),
            facility: Some(self.kind),
            good: Some(self.kind),
            ..Event::new(self.month, kind, actor)
        }
    }

    /// `priced`: fiyatı tesis mi koyuyor (pazar fiyatı kuralında pazarın
    /// olayı yazılır, `markets`)?
    fn facility(
        self,
        f: &FacilityReport,
        (prev, priced): (Option<&CompanyReport>, bool),
    ) -> Result<Vec<Event>, CompanyError> {
        let c = &f.company;
        let mut out = self.money_in(c)?;
        out.extend(self.decision(c, prev));
        out.extend(self.staffing(c)?);
        out.extend(self.pay(c, prev)?);
        if priced && c.next_price != c.price {
            out.push(Event {
                before: some(c.price)?,
                after: some(c.next_price)?,
                extra: some(c.unit_cost)?,
                ..self.event(EventKind::Price, Actor::Facility)
            });
        }
        out.extend(self.materials(f)?);
        out.extend(self.shrinking(f)?);
        out.extend(self.dividend(c)?);
        Ok(out)
    }

    /// Kuruluş parası, biten büyüme ve geri dönen yapım parası.
    fn money_in(self, c: &CompanyReport) -> Result<Vec<Event>, CompanyError> {
        let mut out = Vec::new();
        if c.founding > 0 {
            out.push(Event {
                amount: some(c.founding)?,
                ..self.event(EventKind::Founded, payer(c.founding_firm))
            });
        }
        if c.opened_places > 0 {
            out.push(Event {
                units: some(c.opened_places)?,
                amount: some(c.grant)?,
                ..self.event(EventKind::Grow, payer(c.opened_for))
            });
        }
        if c.returned > 0 {
            out.push(Event {
                amount: some(c.returned)?,
                ..self.event(EventKind::GrantReturn, payer(c.grant_firm))
            });
        }
        Ok(out)
    }

    /// Kadro kararı değiştiyse. İlk ayda (ya da tesis önceki ayda yokken)
    /// karşılaştırılacak bir şey yoktur: başlangıç durumu (kapalı başlayan
    /// tesisler dahil) hamle değildir, `facility_months`'ta görünür.
    fn decision(self, c: &CompanyReport, prev: Option<&CompanyReport>) -> Option<Event> {
        let before = prev?.decision;
        if before == c.decision {
            return None;
        }
        let kind = match c.decision {
            Decision::Closed => EventKind::Close,
            Decision::Idle => EventKind::Idle,
            Decision::InputLimited => EventKind::InputLimited,
            _ => EventKind::Decision,
        };
        Some(Event {
            reason: Some(decision_code(c.decision)),
            previous: Some(decision_code(before)),
            ..self.event(kind, Actor::Facility)
        })
    }

    /// İş açma, kapatma ve durma (açık ama işsiz ve işçisiz kalmak).
    fn staffing(self, c: &CompanyReport) -> Result<Vec<Event>, CompanyError> {
        let mut out = Vec::new();
        let kind = match c.jobs.cmp(&c.jobs_before) {
            std::cmp::Ordering::Greater => Some(EventKind::Hire),
            std::cmp::Ordering::Less => Some(EventKind::Fire),
            std::cmp::Ordering::Equal => None,
        };
        if let Some(kind) = kind {
            out.push(Event {
                reason: Some(decision_code(c.decision)),
                units: some(c.jobs.abs_diff(c.jobs_before))?,
                before: some(c.jobs_before)?,
                after: some(c.jobs)?,
                amount: some(c.staff)?,
                ..self.event(kind, Actor::Facility)
            });
        }
        let stopped = c.jobs_before > 0 && c.jobs == 0 && c.staff == 0;
        if stopped && c.decision != Decision::Closed {
            out.push(Event {
                reason: Some(decision_code(c.decision)),
                ..self.event(EventKind::Stop, Actor::Facility)
            });
        }
        Ok(out)
    }

    /// Maaş kararı: artış, indirim ya da indirimin geri alınması. Önceki ayın
    /// primi ve maaşı `before`, bu ayınki `after`/`amount`.
    fn pay(
        self,
        c: &CompanyReport,
        prev: Option<&CompanyReport>,
    ) -> Result<Option<Event>, CompanyError> {
        let kind = match c.pay_decision {
            PayDecision::Raised => EventKind::PayRaise,
            PayDecision::Lowered | PayDecision::LoweredForLosses => EventKind::PayCut,
            PayDecision::Restored => EventKind::PayRestore,
            PayDecision::Steady
            | PayDecision::Waiting
            | PayDecision::NotProfitable
            | PayDecision::ShortOfCash
            | PayDecision::PriceTooLow
            | PayDecision::AtLimit => return Ok(None),
        };
        Ok(Some(Event {
            reason: Some(pay_code(c.pay_decision)),
            amount: some(c.wage)?,
            price: prev.map(|p| int(p.wage)).transpose()?,
            before: prev.map(|p| int(p.premium_bps)).transpose()?,
            after: some(c.premium_bps)?,
            ..self.event(kind, Actor::Facility)
        }))
    }

    /// Girdi kıtlığı: girdi yetmediği için yapılamayan çıktı.
    fn materials(self, f: &FacilityReport) -> Result<Vec<Event>, CompanyError> {
        let mut out = Vec::new();
        for m in f.materials.iter().filter(|m| m.missing > 0) {
            out.push(Event {
                good: Some(m.good),
                reason: Some(trade_code(m.reason)),
                units: some(m.missing)?,
                before: some(m.ordered)?,
                after: some(m.bought)?,
                ..self.event(EventKind::Shortage, Actor::Facility)
            });
        }
        Ok(out)
    }

    /// Kapanan iş yerleri ve hurdaya çıkan mal ve girdiler.
    fn shrinking(self, f: &FacilityReport) -> Result<Vec<Event>, CompanyError> {
        let c = &f.company;
        let mut out = Vec::new();
        if c.closed_places > 0 {
            out.push(Event {
                units: some(c.closed_places)?,
                ..self.event(EventKind::Shrink, Actor::Facility)
            });
        }
        if c.scrapped > 0 {
            out.push(Event {
                units: some(c.scrapped)?,
                ..self.event(EventKind::Scrap, Actor::Facility)
            });
        }
        for m in f.materials.iter().filter(|m| m.scrapped > 0) {
            out.push(Event {
                good: Some(m.good),
                units: some(m.scrapped)?,
                price: some(m.value)?,
                ..self.event(EventKind::Scrap, Actor::Facility)
            });
        }
        Ok(out)
    }

    /// Kâr payı ya da (zarar ayında kasası olan açık tesiste) dağıtılmayan pay.
    fn dividend(self, c: &CompanyReport) -> Result<Option<Event>, CompanyError> {
        if c.payout > 0 {
            return Ok(Some(Event {
                amount: some(c.payout)?,
                before: some(c.profit)?,
                after: some(c.closing_cash)?,
                ..self.event(EventKind::Dividend, Actor::Facility)
            }));
        }
        if c.profit > 0 || c.closing_cash == 0 || c.decision == Decision::Closed {
            return Ok(None);
        }
        Ok(Some(Event {
            reason: Some("loss"),
            before: Some(c.profit),
            after: some(c.closing_cash)?,
            ..self.event(EventKind::DividendWithheld, Actor::Facility)
        }))
    }
}

/// Bölgeler arası gönderiler: alan tesis yapar, parasını satıcıya ve taşımacıya
/// öder. `amount = birim × (fiyat + taşıma)`.
fn shipments(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let mut out = Vec::with_capacity(report.routes.len());
    for r in &report.routes {
        let buyer = (report.facilities[r.to.index()].get(r.plant))
            .ok_or(CompanyError::Inconsistent("olay: gönderinin alıcısı yok"))?;
        let unit = r
            .price
            .checked_add(r.freight)
            .ok_or(CompanyError::Overflow)?;
        out.push(Event {
            region: Some(r.to.index()),
            other_region: Some(r.from.index()),
            facility: Some(buyer.kind),
            good: Some(r.good),
            reason: Some(route_code(r.kind)),
            amount: times(r.units, unit)?,
            units: some(r.units)?,
            price: some(r.price)?,
            extra: some(r.freight)?,
            ..Event::new(month, EventKind::Shipment, Actor::Facility)
        });
    }
    Ok(out)
}

/// Dış ticaret (devletin ofisi). `amount` ödenen gümrük.
fn foreign(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let Some(trade) = &report.foreign else {
        return Ok(Vec::new());
    };
    let mut out = Vec::with_capacity(trade.routes.len());
    for r in &trade.routes {
        let kind = match r.direction {
            Direction::Import => EventKind::Import,
            Direction::Export => EventKind::Export,
        };
        let facility = (r.plant)
            .and_then(|plant| report.facilities[r.region.index()].get(plant))
            .map(|f| f.kind);
        out.push(Event {
            region: Some(r.region.index()),
            other_region: Some(r.gateway.index()),
            facility,
            good: Some(r.good),
            partner: Some(r.partner),
            reason: r.kind.map(route_code),
            amount: times(r.units, r.tariff)?,
            units: some(r.units)?,
            price: some(r.price)?,
            extra: some(r.tariff)?,
            before: some(r.sea_freight)?,
            after: some(r.inland_freight)?,
            ..Event::new(month, kind, Actor::State)
        });
    }
    Ok(out)
}

/// Devlet: kâr payı vergisi (`amount` vergi, `before` vergiden önce dışarı giden,
/// `price` bağımsızların payı, `extra` firma sahiplerine giden), gümrük
/// değişimleri (`before`/`after` bps, `reason` sebep), bölge başına eğitim
/// harcaması (`amount` bedel, `units` öğrenci, `after` kalite bps, `extra` ayın
/// tavanı), mal başına ihracat primi (`amount` ödenen, `units` primli birim,
/// `extra` malın bütçesi, `before` geçen ayın isteği) ve hazinenin değişimi.
fn state(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let s = &report.state;
    let mut out = Vec::new();
    if s.dividend_tax > 0 {
        let gross = (s.independents_out.checked_add(s.owners_out)).ok_or(CompanyError::Overflow)?;
        out.push(Event {
            reason: Some("dividend"),
            amount: some(s.dividend_tax)?,
            price: some(s.independents_out)?,
            extra: some(s.owners_out)?,
            before: some(gross)?,
            ..Event::new(month, EventKind::DividendTax, Actor::State)
        });
    }
    for review in &s.reviews {
        let Some(reason) = review.outcome.code() else {
            continue;
        };
        out.push(Event {
            good: Some(review.good),
            reason: Some(reason),
            units: some(review.import_share_bps)?,
            extra: some(review.unmet_bps)?,
            before: some(review.before)?,
            after: some(review.after)?,
            ..Event::new(month, EventKind::TariffChange, Actor::State)
        });
    }
    for (region, school) in s.schools.iter().enumerate() {
        if school.spent > 0 {
            out.push(Event {
                region: Some(region),
                reason: Some("education"),
                amount: some(school.spent)?,
                units: some(school.students)?,
                extra: some(s.allowance)?,
                after: some(school.quality_bps)?,
                ..Event::new(month, EventKind::StateSpend, Actor::State)
            });
        }
    }
    out.extend(schools(month, s)?);
    for p in s.premiums.iter().filter(|p| p.paid > 0) {
        out.push(Event {
            good: Some(p.good),
            reason: Some("export"),
            amount: some(p.paid)?,
            units: some(p.units)?,
            extra: some(p.budget)?,
            before: some(p.need)?,
            ..Event::new(month, EventKind::ExportPremium, Actor::State)
        });
    }
    out.extend(public(month, report)?);
    out.extend(buying(month, report)?);
    if s.closing != s.opening {
        out.push(Event {
            amount: some(i128::from(s.closing) - i128::from(s.opening))?,
            before: some(s.opening)?,
            after: some(s.closing)?,
            ..Event::new(month, EventKind::Treasury, Actor::State)
        });
    }
    Ok(out)
}

/// Eğitim talebiyle açılan okullar (§6.12): `reason` düzey (`lise`, `higher`),
/// `units` açılan adım, `before`/`after` o düzeydeki okulların payı (bps),
/// `extra` açık (12 aylık ortalama), `amount` bölgenin bu ayki eğitim bedeli.
fn schools(month: u32, s: &crate::StateReport) -> Result<Vec<Event>, CompanyError> {
    let Some(education) = &s.education else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (region, levels) in education.regions.iter().enumerate() {
        for (level, l) in ["lise", "higher"].into_iter().zip(levels) {
            if l.opened_bps == 0 {
                continue;
            }
            let spent = s.schools.get(region).map_or(0, |x| x.spent);
            out.push(Event {
                region: Some(region),
                reason: Some(level),
                amount: some(spent)?,
                units: some(l.opened_bps)?,
                extra: some(l.gap)?,
                before: some(l.shift_bps - l.opened_bps)?,
                after: some(l.shift_bps)?,
                ..Event::new(month, EventKind::StateSchool, Actor::State)
            });
        }
    }
    Ok(out)
}

/// Kamu tesisleri: yatırım (`amount` bedel, `units` iş yeri, `extra` bölgenin
/// işsizi, `before` karşılanmayan talep), özelleştirme (`amount` bedel, `units`
/// seviye, alan firma `extra`) ve kamu kâr payı (`amount`).
fn public(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let Some(p) = &report.state.public else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    if let Some(b) = p.build {
        out.push(Event {
            region: Some(b.region),
            facility: Some(b.kind),
            amount: some(b.cost)?,
            units: some(b.places)?,
            extra: some(b.unemployed)?,
            before: some(b.unmet)?,
            ..Event::new(month, EventKind::StateBuild, Actor::State)
        });
    }
    for d in report.purchases.iter().filter(|d| d.from_state) {
        out.push(Event {
            region: Some(d.region),
            facility: Some(d.kind),
            amount: some(d.price)?,
            units: some(d.levels)?,
            extra: some(d.firm)?,
            ..Event::new(month, EventKind::StateSell, Actor::State)
        });
    }
    if p.income > 0 {
        out.push(Event {
            amount: some(p.income)?,
            ..Event::new(month, EventKind::PlantIncome, Actor::State)
        });
    }
    Ok(out)
}

/// Devlet alımı: teslim edilen her satır (`region` satan bölge, yurt dışında
/// yok; `other_region` teslim yeri, `amount` ödenen, `units` teslim, `price`
/// birim fiyat, `extra` birim taşıma, `before` istenen, `reason` biçim) ve
/// ihale ayında her sözleşme (`units` aylık dilim, `price` sözleşme fiyatı,
/// `extra` birim taşıma, `after` süre ay).
fn buying(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let Some(b) = &report.state.buying else {
        return Ok(Vec::new());
    };
    let form = match b.form {
        crate::BuyForm::Market => "market",
        crate::BuyForm::Tender => "tender",
    };
    let mut out = Vec::new();
    for c in &b.tendered {
        out.push(Event {
            region: Some(c.region),
            other_region: Some(b.delivery),
            good: Some(c.good),
            units: some(c.units)?,
            price: some(c.price)?,
            extra: some(c.freight)?,
            after: some(c.months_left)?,
            ..Event::new(month, EventKind::StateTender, Actor::State)
        });
    }
    for l in b.lines.iter().filter(|l| l.units > 0) {
        out.push(Event {
            region: l.region,
            other_region: Some(b.delivery),
            good: Some(l.good),
            reason: Some(form),
            amount: some(l.cost().ok_or(CompanyError::Overflow)?)?,
            units: some(l.units)?,
            price: some(l.price)?,
            extra: some(l.freight)?,
            before: some(l.wanted)?,
            ..Event::new(month, EventKind::StateBuy, Actor::State)
        });
    }
    Ok(out)
}

/// Firmaların aldığı kâr payı ve sahibine gönderdiği para.
fn firms(month: u32, report: &MonthReport) -> Result<Vec<Event>, CompanyError> {
    let mut out = Vec::new();
    for (id, f) in report.firms.iter().enumerate() {
        if f.payouts > 0 {
            out.push(Event {
                amount: some(f.payouts)?,
                units: some(f.levels)?,
                before: some(f.opening)?,
                after: some(f.kept)?,
                ..Event::new(month, EventKind::FirmDividend, Actor::Firm(id))
            });
        }
        if f.to_owner > 0 {
            out.push(Event {
                amount: some(f.to_owner)?,
                extra: some(f.excess)?,
                after: some(f.closing)?,
                ..Event::new(month, EventKind::FirmToOwner, Actor::Firm(id))
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
