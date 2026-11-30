//! Eski senaryoların sonuçları yanlışlıkla değişmesin.
//!
//! Her satır bir ay, her bölge için: nüfus, işsiz, refah, toplam gelir. Bir
//! kural bilerek değişirse `golden.json`, farkı açıklanarak yenilenir.

use std::collections::BTreeMap;

use moneywar_society::{History, Region, Scenario, run};

type Month = (usize, Vec<[u64; 4]>);

const SCENARIOS: [(&str, &str); 10] = [
    ("baseline", include_str!("../scenarios/baseline.json")),
    ("growing", include_str!("../scenarios/growing.json")),
    ("aging", include_str!("../scenarios/aging.json")),
    ("crisis", include_str!("../scenarios/crisis.json")),
    (
        "price_crisis",
        include_str!("../scenarios/price_crisis.json"),
    ),
    ("craft", include_str!("../scenarios/craft.json")),
    ("mixed", include_str!("../scenarios/mixed.json")),
    ("away", include_str!("../scenarios/away.json")),
    ("migration", include_str!("../scenarios/migration.json")),
    ("together", include_str!("../scenarios/together.json")),
];

fn summary(h: &History, month: usize, region: Region) -> [u64; 4] {
    let state = &h.states()[month];
    let income = &h.reports()[month - 1].income[region.index()];
    [
        state.region(region).total(),
        state.labor(region).unemployed_total(),
        u64::from(state.wellbeing(region)),
        income.wages + income.support + income.sent,
    ]
}

#[test]
fn known_scenarios_keep_their_results() {
    let expected: BTreeMap<String, Vec<Month>> =
        serde_json::from_str(include_str!("golden.json")).unwrap();
    assert_eq!(expected.len(), SCENARIOS.len());
    for (name, json) in SCENARIOS {
        let h = run(&Scenario::from_json(json).unwrap(), 500).unwrap();
        for (month, regions) in &expected[name] {
            let actual = Region::ALL.map(|r| summary(&h, *month, r));
            assert_eq!(actual.as_slice(), regions, "{name}, ay {month}");
        }
    }
}
