//! Kurtarma yok; durmuş tesis küçülür ve kapanır (`docs/company-rivals-plan.md`,
//! "Seviyeli tek tesis", 9. karar; `docs/goods-chains-plan.md` §4.6).
//!
//! Eski kural: kasası en küçük kadroya yetmeyen tesis, çalışabilecekse dış
//! parayla kurtarılırdı (en çok 12 ayda bir; firmalar o tesisteki seviyelerini
//! kaybederdi). Yeni kural: dış para yoktur. Parası yetmeyen tesis durur (işçisi
//! ve işi yok, üretmez); durmuş tesis her ay bir büyüme adımı kadar tam seviye
//! kaybeder (kaldırma sırası bugünkü gibi), son seviye de gidince kapanır.
//! Kapanan tesisin bütün kasası sahiplerine ödenir, kalan malı ve girdileri
//! hurdaya çıkar (değeri zarar olarak yazılır); kapalı tesisin işi, siparişi,
//! satışı ve alımı yoktur.

mod common;

use common::{
    STEPS, Shipped, check_books, check_shrinking, equal, firm_less, is_stopped, kind_reports,
    materials, play, rules, scenario,
};
use moneywar_companies::{CompanyReport, History, Kind};
use moneywar_society::{Event, Region, Scenario};

const MONTHS: u32 = 240;

/// `region`'da `from`–`to`. aylar maaşlar iki katı; ticaret açıkken bölgenin
/// tarlası ithal tahılla yarışamaz, zarar eder, kasası erir ve durur.
///
/// Eskiden bu testler kötü hasatla (13–72. ay %10) tarlayı kurutuyordu: tarla
/// bütün kadrosuyla az üretip kasasını eritiyordu. Girdi sınırıyla (kötü hasatta
/// tarla ancak ürünü toplayacak kadar el çalıştırır) kötü hasat tarlayı artık
/// kapatmaz; durma ve kapanma bugün gerçek zararla gelir.
fn dear(region: Region, from: u32, to: u32) -> Scenario {
    let mut event = Event::new("pahalı emek", Some(region), from, to);
    event.wages_bps = 20_000;
    Scenario {
        events: vec![event],
        ..scenario("baseline")
    }
}

/// `m`. ayın (1'den) `kind` tesisinin kaydı.
fn month(h: &History, m: usize, region: Region, kind: Kind) -> &CompanyReport {
    &kind_reports(&h.reports()[m - 1], region.index(), kind)[0].company
}

/// Eski: hasatsız kalan tesis, hasat dönünce kayıtlı dış parayla el değiştirirdi.
/// Yeni: kimse kurtarmaz; Ege'nin tarlası durur, her ay bir adım küçülür ve
/// kapanır; hesaplar her ay tutar; başka bölgede tesis durmaz.
#[test]
fn a_stopped_facility_shrinks_and_closes_instead_of_a_rescue() {
    let h = play(&dear(Region::Ege, 13, MONTHS), &firm_less(equal()), MONTHS);
    check_books(&h);
    let mut closures = 0;
    for kind in [Kind::FOOD, Kind::RAW] {
        closures += usize::from(check_shrinking(&h, Region::Ege, kind).is_some());
    }
    assert!(closures > 0, "Ege'de bir tesis kapanmalı");
    for region in Region::ALL.into_iter().filter(|r| *r != Region::Ege) {
        for m in 1..=MONTHS as usize {
            for kind in [Kind::FOOD, Kind::RAW] {
                let r = month(&h, m, region, kind);
                assert!(!is_stopped(r), "ay {m} {}", region.name());
            }
        }
    }
}

/// Firmalı oyunda kaldırma bugünkü sırayla firmaların seviyelerini de alır;
/// kapanan tesisin defteri seviyesizdir, son kâr payı ay başı defteriyle bölünür
/// (firma hesabı her ay tutar, `check_books`).
#[test]
fn firm_levels_go_with_a_closing_facility() {
    let h = play(&dear(Region::Ege, 13, MONTHS), &equal(), MONTHS);
    check_books(&h);
    let last = h.last();
    let closed: Vec<Kind> = [Kind::FOOD, Kind::RAW]
        .into_iter()
        .filter(|kind| last.facility(Region::Ege, *kind).unwrap().company.capacity == 0)
        .collect();
    assert!(!closed.is_empty(), "Ege'de bir tesis kapanmalı");
    for kind in [Kind::FOOD, Kind::RAW] {
        check_shrinking(&h, Region::Ege, kind);
    }
}

/// Ticaret açıkken Ege'nin tarlası kapalıyken gıda tesisi bütün tahılını
/// dışarıdan, kıtlık alımı olarak alır (yerel satıcı yok; ucuz alım sınırı
/// uygulanmaz); kapalı tarla satmaz. Maaşlar dönünce tarla yeniden kurulur.
#[test]
fn buyers_import_everything_after_their_seller_closes() {
    let h = play(&dear(Region::Ege, 13, 72), &firm_less(equal()), STEPS);
    check_books(&h);
    let is_shut = |m: usize| h.worlds()[m].raw_plant(Region::Ege).company.capacity == 0;
    let shut = (1..=STEPS as usize)
        .find(|m| is_shut(*m))
        .expect("Ege'nin tarlası kapanmalı");
    let refounded = (shut..=STEPS as usize).find(|m| !is_shut(*m));
    assert!(
        refounded.is_some(),
        "maaşlar dönünce tarla yeniden kurulmalı"
    );
    for m in (shut + 1..=STEPS as usize).filter(|m| is_shut(*m - 1) && is_shut(*m)) {
        let bin = materials(&h, m, Region::Ege);
        assert_eq!((bin.imported, bin.cheap), (bin.bought, 0), "ay {m}");
        let raw = month(&h, m, Region::Ege, Kind::RAW);
        assert_eq!((raw.sold, raw.sales), (0, 0), "ay {m}");
    }
    let late = STEPS as usize;
    assert!(
        materials(&h, late, Region::Ege).bought > 0,
        "gıda tesisi alıyor"
    );
}

/// Geçici pahalı emek (Ege, 61–96. ay maaşlar iki katı; sonra normal; eskiden
/// geçici kötü hasat, bkz. `dear`) gönderilen kurallarla: tarla zarar eder, durur
/// ve kapanır; maaşlar dönünce gerçek bir pazarı olduğu için (gıda tesisinin
/// bütün tahılı) önce bir firma yeniden kurar ve kurulan tesis oyunun sonuna
/// kadar bir daha kapanmaz. Eskiden yeniden kurulan küçük tarla ~18 ay sonra
/// yine kapanıyordu: kıtlıkta ucuz alım payı bütün siparişten alınıp yerel
/// stoğun karşıladığı kısma kırpılıyor, %2'lik fiyat farkı küçük yerel
/// satıcının bütün satışını götürüyordu.
#[test]
fn a_farm_closed_by_a_temporary_loss_is_refounded_and_stays_open() {
    let s = dear(Region::Ege, 61, 96);
    let h = play(&s, &rules(), STEPS);
    check_books(&h);
    let capacity = |m: usize| h.worlds()[m].raw_plant(Region::Ege).company.capacity;
    let shut = (1..=STEPS as usize)
        .find(|m| capacity(*m) == 0)
        .expect("Ege'nin tarlası kapanmalı");
    let refounds: Vec<_> = (h.reports().iter())
        .flat_map(|r| r.refounds.iter())
        .filter(|f| (f.region, f.kind) == (Region::Ege.index(), Kind::RAW))
        .collect();
    assert_eq!(refounds.len(), 1, "{refounds:#?}");
    assert!(refounds[0].firm.is_some(), "önce firmalar kurar");
    let opened = (shut..=STEPS as usize)
        .find(|m| capacity(*m) > 0)
        .expect("tarla yeniden açılmalı");
    for m in opened..=STEPS as usize {
        assert!(capacity(m) > 0, "ay {m}: yeniden kurulan tarla kapandı");
    }
}
