//! Оболочка GENOME WAR на Bevy (ADR-001/002).
//!
//! Этап Э2 «первая 3D-сцена» подключает Bevy 0.20 отдельным PR-ом
//! (каркас держит место сборки и не тянет GPU-зависимости на runner).
//!
//! Пока оболочка экспортирует контракты ядра для сцены «Вышка 443-я»:
//! карта 20×20…40×28 клеток (GDD табл. 1), ход миссии 20–45 минут.

/// Минимальная сторона карты в клетках (GDD табл. 1: карты 20×20…40×28).
pub const MAP_MIN: u8 = 20;
/// Максимальная ширина карты в клетках.
pub const MAP_MAX_W: u8 = 40;
/// Максимальная высота карты в клетках.
pub const MAP_MAX_H: u8 = 28;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_bounds_match_gdd() {
        assert_eq!(MAP_MIN, 20);
        assert_eq!((MAP_MAX_W, MAP_MAX_H), (40, 28));
    }

    #[test]
    fn map_fits_gdd_bounds() {
        let w = 24;
        let h = 20;
        assert!((MAP_MIN..=MAP_MAX_W).contains(&w));
        assert!((MAP_MIN..=MAP_MAX_H).contains(&h));
    }
}
