//! Спектр РЭБ — второй слой карты (GDD v0.2, гл. 7.3).
//!
//! Пять состояний клетки спектра: территория, которой игрок управляет
//! как информацией. Главная непроверенная гипотеза проекта: читаемость
//! состояния за 5 секунд (проверяется макетами до любых арт-вложений).

/// Пять состояний спектра РЭБ: от «чисто» до «мёртвой зоны».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spectrum {
    /// Чистый эфир: связь и сенсоры работают.
    Clean,
    /// Помехи: часть функций деградировала.
    Noisy,
    /// Глушение: связь рвётся.
    Jammed,
    /// Перехват: противник читает вас.
    Intercepted,
    /// Мёртвая зона: ничего не работает.
    DeadZone,
}

impl Spectrum {
    /// Все пять состояний в порядке деградации.
    pub const ALL: [Spectrum; 5] = [
        Spectrum::Clean,
        Spectrum::Noisy,
        Spectrum::Jammed,
        Spectrum::Intercepted,
        Spectrum::DeadZone,
    ];

    /// Следующая ступень деградации (хуже на одну).
    #[must_use]
    pub fn degrade(self) -> Self {
        let idx = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[(idx + 1).min(Self::ALL.len() - 1)]
    }

    /// Одна ступень восстановления (лучше на одну, не выше «чисто»).
    #[must_use]
    pub fn repair(self) -> Self {
        let idx = Self::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Self::ALL[idx.saturating_sub(1)]
    }
}
