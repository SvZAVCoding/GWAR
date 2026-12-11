//! genome-sim — симулятор как отдел QA (GDD v0.2, гл. 16.1).
//!
//! Прогоняет партии на детерминированном сиде и сводит финалы.
//! Ворота G0: сид-регресс 10 000 прогонов, 112 финалов ≥ 1 %,
//! стоп-гены — ноль нарушений. Полный перенос симулятора v1.1 —
//! задача T-0003-002 (ждёт исходники от человека).

pub mod report;

/// Число прогонов сид-регресса для ворот G0 (GDD гл. 15.3).
pub const SIM_RUNS_G0: u32 = 10_000;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::FinalTally;

    #[test]
    fn g0_runs_match_gdd() {
        assert_eq!(SIM_RUNS_G0, 10_000);
    }

    #[test]
    fn tally_counts_finales() {
        let mut t = FinalTally::new();
        t.add("E0");
        t.add("E0");
        t.add("E3");
        assert_eq!(t.count("E0"), 2);
        assert_eq!(t.count("E3"), 1);
        assert_eq!(t.distinct(), 2);
    }
}
