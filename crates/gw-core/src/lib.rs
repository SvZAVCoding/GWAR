//! GENOME WAR — чистое ядро (GDD v0.2, гл. 5–7).
//!
//! Ядро детерминировано: один и тот же сид даёт одну и ту же партию
//! на любой платформе (мастер-сид 20261103, GDD гл. 13.2).
//! Никакого I/O и движков: только чистые типы и функции.

pub mod genome;
pub mod rng;
pub mod spectrum;

/// Мастер-сид детерминизма: 20261103 — канон v1.2 «Эталон» (GDD гл. 13.2).
pub const MASTER_SEED: u64 = 20_261_103;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::Genome;
    use crate::genome::GenomeKind;
    use crate::rng::SplitMix64;
    use crate::spectrum::Spectrum;

    #[test]
    fn master_seed_matches_gdd() {
        assert_eq!(MASTER_SEED, 20_261_103);
    }

    #[test]
    fn rng_is_deterministic() {
        let mut a = SplitMix64::new(MASTER_SEED);
        let mut b = SplitMix64::new(MASTER_SEED);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn rng_sequence_differs_by_seed() {
        let mut a = SplitMix64::new(MASTER_SEED);
        let mut b = SplitMix64::new(MASTER_SEED + 1);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn rng_below_bound_stays_in_bound() {
        let mut rng = SplitMix64::new(MASTER_SEED);
        for _ in 0..1000 {
            assert!(rng.below(6) < 6);
        }
    }

    #[test]
    fn rng_below_rejects_tail_for_debias() {
        // Большая граница: хвост сверх кратного — почти четверть диапазона,
        // ветка отбраковки срабатывает на мастер-сиде уже на 5-м вызове.
        let mut rng = SplitMix64::new(MASTER_SEED);
        let bound = (1u64 << 61) + 1;
        for _ in 0..64 {
            assert!(rng.below(bound) < bound);
        }
    }

    #[test]
    fn genome_mutates_state() {
        let mut g = Genome::new(GenomeKind::Mission);
        assert_eq!(g.kind, GenomeKind::Mission);
        g.mutate(1);
        assert_eq!(g.state, 1);
    }

    #[test]
    fn genome_eight_kinds() {
        assert_eq!(GenomeKind::ALL.len(), 8);
    }

    #[test]
    fn spectrum_five_states() {
        assert_eq!(Spectrum::ALL.len(), 5);
        assert_eq!(Spectrum::ALL[0], Spectrum::Clean);
        assert_eq!(Spectrum::ALL[4], Spectrum::DeadZone);
    }

    #[test]
    fn spectrum_degrades_and_repair() {
        let mut s = Spectrum::Clean;
        s = s.degrade().degrade();
        assert_eq!(s, Spectrum::Jammed);
        s = s.repair();
        assert_eq!(s, Spectrum::Clean.degrade());
    }
}
