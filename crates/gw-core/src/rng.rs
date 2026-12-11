//! Детерминированный генератор `SplitMix64` для ядра GENOME WAR.
//!
//! Выбран как эталонный PRNG: без состояния платформы, воспроизводим
//! бит-в-бит (требование GDD гл. 13.2 «Детерминизм и сиды»).

/// Генератор `SplitMix64` — один `u64` состояния, детерминирован и быстр.
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// Новый генератор из сида. Один сид — одна последовательность.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Следующее 64-битное число.
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Число строго ниже `bound` (bound > 0): игральная кость d6 и индексы клеток.
    #[must_use]
    pub fn below(&mut self, bound: u64) -> u64 {
        debug_assert!(bound > 0);
        // По модулю степени двойки смещение ничтожно для игровых целей,
        // но держим честный отказ от bias: отбрасываем хвост сверх кратного.
        let zone = u64::MAX - (u64::MAX - bound + 1) % bound;
        loop {
            let v = self.next_u64();
            if v <= zone {
                return v % bound;
            }
        }
    }
}
