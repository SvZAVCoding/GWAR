//! Свод финалов симуляции: девять исходов E0–E8 плюс мост-финалы (GDD гл. 9.4).

use std::collections::BTreeMap;

/// Счётчик финалов по идентификаторам исходов.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FinalTally {
    counts: BTreeMap<String, u32>,
}

impl FinalTally {
    /// Пустой свод.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Засчитать достигнутый финал.
    pub fn add(&mut self, ending: &str) {
        *self.counts.entry(ending.to_owned()).or_insert(0) += 1;
    }

    /// Сколько раз выпал данный финал.
    #[must_use]
    pub fn count(&self, ending: &str) -> u32 {
        self.counts.get(ending).copied().unwrap_or(0)
    }

    /// Сколько разных финалов встретилось.
    #[must_use]
    pub fn distinct(&self) -> usize {
        self.counts.len()
    }
}
