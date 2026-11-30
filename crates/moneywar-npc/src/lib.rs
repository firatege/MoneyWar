//! NPC davranış motoru.
//!
//! İki dispatcher var:
//! - [`behavior`]: utility scoring + role-shaped enumeration (default; Easy/Medium/Hard).
//! - [`synthetic`]: AI'sız sade kurallar (ekonomi testi baseline'ı).
//!
//! `decide_all_npcs` her NPC için seçilen [`Difficulty`]'ye göre uygun
//! dispatcher'ı çağırır.
//!
//! # Determinism
//!
//! `decide` RNG alır; aynı (state, rng) → aynı komut seti. Motor, NPC'leri
//! `decide_all_npcs` üzerinden her tick seed'e göre karışan sırada işler
//! (bkz. [`turn_order`]).

pub mod behavior;
mod error;
pub mod synthetic;

pub use error::NpcError;

use moneywar_domain::{Command, GameState, PlayerId, Tick};
use rand_chacha::ChaCha8Rng;

pub use behavior::{AgentBrain, BrainPool};

/// NPC zorluk seviyesi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Difficulty {
    /// Yumuşak rekabet — TUI default. Az aksiyon, sessiz, eşik yüksek.
    #[default]
    Easy,
    /// Dengeli rekabet. Sim eşik testleri için tutuluyor; TUI cycle'da yok.
    Medium,
    /// Agresif — tüm aday seti, sessizlik yok.
    Hard,
    /// AI'sız sade kurallar — ekonomi mekaniği testi baseline'ı (sim only).
    Synthetic,
}

impl Difficulty {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy (yumuşak)",
            Self::Medium => "Medium (dengeli)",
            Self::Hard => "Hard (agresif)",
            Self::Synthetic => "Synthetic (sim baseline)",
        }
    }

    /// TUI'de cycle: Easy ↔ Hard. Medium ve Synthetic sim'e özel, döngüde yok.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Easy => Self::Hard,
            Self::Hard | Self::Medium | Self::Synthetic => Self::Easy,
        }
    }

    /// Bu zorluğun behavior motor parametreleri.
    #[must_use]
    pub const fn behavior(self) -> behavior::BehaviorDifficulty {
        match self {
            Self::Easy => behavior::BehaviorDifficulty::EASY,
            Self::Medium | Self::Synthetic => behavior::BehaviorDifficulty::MEDIUM,
            Self::Hard => behavior::BehaviorDifficulty::HARD,
        }
    }
}

/// NPC `OrderId` ofseti — insan oyuncu havuzu ile çakışmasın diye yüksek ofsetli.
/// `seq` aynı tick'te birden çok emir verme imkanı verir (max ~100/oyuncu).
#[must_use]
pub fn npc_order_id(player_id: PlayerId, tick: Tick, seq: u32) -> u64 {
    moneywar_domain::balance::NPC_ORDER_ID_OFFSET
        .saturating_add(u64::from(tick.value()).saturating_mul(100_000))
        .saturating_add((player_id.value() % 1_000).saturating_mul(100))
        .saturating_add(u64::from(seq).min(99))
}

/// Bu tick'in karar sırası — `(oda, tick)`'e göre karışır, deterministik.
///
/// Sıra iki yerde avantajdır: öndeki NPC'nin fabrika hamlesini sonrakiler
/// görür, komutları da motor bu sırayla işler. Atıl fabrika devralma "ilk
/// gelen alır" olduğu için sabit ID sırası ilk 5 firmaya sezonların %90'ını
/// kazandırıyordu. Karar ve komut sırası **birlikte** karışmalı: yalnız
/// devralma komutları karışınca avantaj sondaki firmalara geçti (%35).
fn turn_order(state: &GameState, tick: Tick, ids: Vec<PlayerId>) -> Vec<PlayerId> {
    /// Aynı `(oda, tick)`'i kullanan başka karmalarla çakışmasın.
    const TURN_ORDER_SALT: u64 = 0x7475_726E;
    let mut order = ids;
    order.sort_by_cached_key(|id| {
        let key = [
            TURN_ORDER_SALT,
            state.room_id.value(),
            u64::from(tick.value()),
            id.value(),
        ];
        (moneywar_engine::stable_hash(&key), *id)
    });
    order
}

/// Tüm NPC'ler için bu tick'e ait komut setini, verilen zorluğa göre üret.
#[must_use]
pub fn decide_all_npcs(
    state: &GameState,
    rng: &mut ChaCha8Rng,
    tick: Tick,
    difficulty: Difficulty,
    brains: &mut BrainPool,
) -> Vec<Command> {
    let world_id = PlayerId::new(moneywar_domain::balance::WORLD_PLAYER_ID_VALUE);
    let npc_ids: Vec<PlayerId> = state
        .players
        .iter()
        .filter_map(|(id, p)| {
            // World player engine-driven (tick_world_factories) — AI dispatch'e
            // dahil değil, npc_kind None.
            if *id == world_id {
                return None;
            }
            // Batmış firma karar vermez — tasfiye edildi, sahadan çekildi.
            if state.intrigue.bankrupt.contains(id) {
                return None;
            }
            if p.is_npc { Some(*id) } else { None }
        })
        .collect();
    // Brain sync: yeni NPC'lere boş beyin ekle, sonra tüm beyinleri gözlemle.
    brains.sync_players(state);
    brains.observe_all(state);

    // Shadow state: NPC'ler sıralı işlenir, her birinin kararı bir sonrakine
    // görünür. Tick içi state immutable problemi çözülür → 5 Sanayici aynı
    // anda "Ist-Kumas boş" diyemez, ikinci NPC ilkini görür.
    let mut shadow = state.clone();
    let mut cmds = Vec::new();
    for pid in turn_order(state, tick, npc_ids) {
        let brain = brains.0.get(&pid).map(|b| b as &AgentBrain);
        let next = match difficulty {
            Difficulty::Synthetic => synthetic::decide_synthetic(&shadow, pid, tick),
            Difficulty::Easy | Difficulty::Medium | Difficulty::Hard => {
                behavior::decide_behavior(&shadow, pid, rng, tick, difficulty.behavior(), brain)
            }
        };
        // Shadow'a komutları yansıt — sonraki NPC güncel durumu görür.
        for cmd in &next {
            match cmd {
                moneywar_domain::Command::BuildFactory { owner, city, product } => {
                    // Fabrika ekle
                    let next_id = shadow.counters.next_factory_id;
                    shadow.counters.next_factory_id = shadow.counters.next_factory_id.saturating_add(1);
                    let fid = moneywar_domain::FactoryId::new(next_id);
                    if let Ok(f) = moneywar_domain::Factory::new(fid, *owner, *city, *product) {
                        shadow.factories.insert(fid, f);
                    }
                    // Cash'i düş — sonraki NPC gerçek nakit görür
                    let owned_before = shadow.factories.values()
                        .filter(|f| f.owner == *owner)
                        .count()
                        .saturating_sub(1) as u32;
                    let cost = moneywar_domain::Factory::build_cost(owned_before);
                    if let Some(p) = shadow.players.get_mut(owner) {
                        let _ = p.debit(cost);
                    }
                }
                moneywar_domain::Command::BuildPrivateFarm { owner, .. }
                | moneywar_domain::Command::DemolishFactory { owner, .. } => {
                    // Tarla/kapatma da nakit etkisi var ama fabrika kadar kritik değil
                    let _ = owner;
                }
                _ => {}
            }
        }
        cmds.extend(next);
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_order_ids_do_not_collide_within_tick() {
        let mut ids = std::collections::BTreeSet::new();
        for i in 0..10u64 {
            for seq in 0..5u32 {
                let id = npc_order_id(PlayerId::new(i), Tick::new(1), seq);
                assert!(ids.insert(id), "collision at player {i} seq {seq}");
            }
        }
    }

    #[test]
    fn turn_order_is_deterministic_and_keeps_everyone() {
        let s = GameState::new(
            moneywar_domain::RoomId::new(7),
            moneywar_domain::RoomConfig::hizli(),
        );
        let ids: Vec<PlayerId> = (100..110).map(PlayerId::new).collect();
        let a = turn_order(&s, Tick::new(3), ids.clone());
        assert_eq!(a, turn_order(&s, Tick::new(3), ids.clone()));
        let mut sorted = a;
        sorted.sort();
        assert_eq!(sorted, ids);
    }

    #[test]
    fn turn_order_gives_every_player_the_first_turn() {
        // 10 oyuncu × 1000 tick → beklenen 100, standart sapma ~9,5.
        let s = GameState::new(
            moneywar_domain::RoomId::new(7),
            moneywar_domain::RoomConfig::hizli(),
        );
        let ids: Vec<PlayerId> = (100..110).map(PlayerId::new).collect();
        let mut first = std::collections::BTreeMap::<PlayerId, u32>::new();
        for t in 1..=1_000 {
            *first
                .entry(turn_order(&s, Tick::new(t), ids.clone())[0])
                .or_default() += 1;
        }
        for id in ids {
            let n = first.get(&id).copied().unwrap_or(0);
            assert!((60..=140).contains(&n), "{id} {n} kez ilk sırada");
        }
    }

    #[test]
    fn difficulty_next_cycles_through_all_variants() {
        let mut d = Difficulty::Easy;
        for _ in 0..4 {
            d = d.next();
        }
        // 4 next çağrısı sonrası başa dönmeli.
        assert_eq!(d, Difficulty::Easy);
    }

    #[test]
    fn synthetic_uses_medium_behavior_difficulty() {
        // Synthetic kendi dispatcher'ını kullanır, ama API uyumu için mapping var.
        assert_eq!(
            Difficulty::Synthetic.behavior(),
            behavior::BehaviorDifficulty::MEDIUM
        );
    }
}
