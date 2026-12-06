use super::*;

fn country() -> CompanyRules {
    CompanyRules::from_json(include_str!("../../scenarios/country.json")).unwrap()
}

fn character(name: &str, limits: (u32, u32), reserve_bps: u32, goal: Goal) -> CharacterRules {
    CharacterRules {
        name: name.into(),
        payback_months: limits.0,
        bad_payback_months: limits.1,
        reserve_bps,
        goal,
        prefer: Prefer::default(),
        coverage_bps: None,
    }
}

/// Beş karakter: ikincisi bölge ve tür tercihli, üçüncüsü yalnız kurdurma ister.
fn five() -> Vec<CharacterRules> {
    let mut all = vec![
        character("a", (144, 180), 0, Goal::Gain),
        character("b", (64, 80), 5_000, Goal::Payback),
        character("c", (96, 120), 2_500, Goal::Payback),
        character("d", (96, 120), 2_500, Goal::Payback),
        character("e", (96, 120), 0, Goal::Payback),
    ];
    all[1].prefer = Prefer {
        deal: None,
        facilities: vec!["orchard".into(), "food_plant".into()],
        regions: vec!["ege".into()],
    };
    all[2].prefer.deal = Some(DealKind::Build);
    all
}

fn with(characters: Option<Vec<CharacterRules>>) -> CompanyRules {
    let rules = country();
    let firms = rules.firms.clone().map(|f| FirmRules { characters, ..f });
    CompanyRules { firms, ..rules }
}

fn firms(rules: &CompanyRules) -> &FirmRules {
    rules.firms.as_ref().unwrap()
}

/// Karakter yoksa sınırlar ortak `deals`, yedek 0, kasanın hepsi harcanabilir.
#[test]
fn without_characters_everyone_uses_the_common_rule() {
    let rules = country();
    let f = firms(&rules);
    let deals = f.deals.unwrap();
    for firm in 0..5 {
        assert_eq!(f.limits(&deals, firm), (96, 120));
        assert_eq!(f.reserve(firm), 0);
        assert_eq!(f.spendable(firm, 1_234), 1_234);
    }
    assert_eq!(tastes(&rules).unwrap(), Tastes::default());
}

/// Her firmanın kendi sınırları ve yedeği: başlangıç kasasının payı (aşağı).
#[test]
fn each_firm_has_its_own_limits_and_reserve() {
    let rules = with(Some(five()));
    let f = firms(&rules);
    let deals = f.deals.unwrap();
    assert_eq!(f.limits(&deals, 0), (144, 180));
    assert_eq!(f.limits(&deals, 1), (64, 80));
    assert_eq!(f.limits(&deals, 4), (96, 120));
    // start_fund 15.407.146: yarısı 7.703.573, çeyreği 3.851.786 (aşağı).
    assert_eq!(f.reserve(1), 7_703_573);
    assert_eq!(f.reserve(2), 3_851_786);
    assert_eq!(f.reserve(0), 0);
    assert_eq!(f.spendable(1, 10_000_000), 2_296_427);
    assert_eq!(f.spendable(1, 7_000_000), 0);
    // Listede olmayan firma (ör. yeni yuva sayısı) ortak kuralla.
    assert_eq!(f.limits(&deals, 9), (96, 120));
}

/// Tercihler kimlikten tür ve bölge sırasına çözülür; uyma kuralı hepsi birden.
#[test]
fn tastes_resolve_ids_and_likes_needs_every_field() {
    let rules = with(Some(five()));
    let t = tastes(&rules).unwrap();
    let b = t.of(1).unwrap();
    assert_eq!((b.kinds.clone(), b.regions.clone()), (vec![2, 0], vec![1]));
    assert_eq!(b.reserve, 7_703_573);
    let (orchard, steel) = (Kind::new(2).unwrap(), Kind::new(11).unwrap());
    assert!(b.likes(DealKind::Buy, 1, orchard));
    assert!(b.likes(DealKind::Build, 1, orchard));
    assert!(!b.likes(DealKind::Buy, 0, orchard));
    assert!(!b.likes(DealKind::Buy, 1, steel));
    let c = t.of(2).unwrap();
    assert!(c.likes(DealKind::Build, 6, steel));
    assert!(!c.likes(DealKind::Buy, 6, steel));
    assert_eq!(t.of(0).unwrap().goal, Goal::Gain);
    assert!(t.of(4).unwrap().likes(DealKind::Buy, 3, steel));
    assert_eq!(t.of(5), None);
    assert_eq!(b.spendable(7_703_574), 1);
}

/// Bozuk karakterler reddedilir.
#[test]
fn bad_characters_are_rejected() {
    let json = |rules: &CompanyRules| rules.validate();
    assert!(json(&with(Some(five()))).is_ok());
    assert!(json(&with(Some(five()[..4].to_vec()))).is_err());
    let broken = |change: &dyn Fn(&mut CharacterRules)| {
        let mut all = five();
        change(&mut all[3]);
        json(&with(Some(all))).is_err()
    };
    assert!(broken(&|c| c.payback_months = 0));
    assert!(broken(&|c| c.bad_payback_months = 241));
    assert!(broken(&|c| c.reserve_bps = 10_001));
    assert!(broken(&|c| c.name = " ".into()));
    assert!(broken(&|c| c.prefer.facilities = vec!["mint".into()]));
    assert!(broken(
        &|c| c.prefer.regions = vec!["ege".into(), "ege".into()]
    ));
    assert!(broken(&|c| c.prefer.regions = vec!["paris".into()]));
    // İşlem kuralı olmadan karakter anlamsız.
    let mut no_deals = with(Some(five()));
    if let Some(f) = no_deals.firms.as_mut() {
        f.deals = None;
        f.purchase = None;
        f.failure = None;
    }
    assert!(json(&no_deals).is_err());
}

/// JSON'da yazılır: tercih alanları isteğe bağlı, bilinmeyen alan reddedilir.
#[test]
fn characters_read_from_json() {
    let c: CharacterRules = serde_json::from_str(
        r#"{"name": "temkinli", "payback_months": 64, "bad_payback_months": 80,
            "reserve_bps": 5000, "goal": "payback", "prefer": {"deal": "buy"}}"#,
    )
    .unwrap();
    assert_eq!(c.prefer.deal, Some(DealKind::Buy));
    assert!(c.prefer.facilities.is_empty());
    let bad = serde_json::from_str::<CharacterRules>(
        r#"{"name": "x", "payback_months": 1, "bad_payback_months": 1,
            "reserve_bps": 0, "goal": "gain", "risk": 3}"#,
    );
    assert!(bad.is_err());
}
