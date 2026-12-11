//! Геномная система — ядро игры (GDD v0.2, гл. 5).
//!
//! Восемь геномов — живых машин состояний: мутируют от решений игрока
//! и определяют тон реплик, состав миссий, поведение врага и финал.

/// Восемь геномов по GDD гл. 5.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenomeKind {
    /// Персонажи отряда.
    Character,
    /// Сюжет и узлы кампании.
    Plot,
    /// Мир и театры войны.
    World,
    /// NPC и гражданские.
    Npc,
    /// Тыл и снабжение.
    Rear,
    /// Информация и разведка.
    Intel,
    /// Антагонисты и немезиды.
    Antagonist,
    /// Миссии (геном M, гл. 8).
    Mission,
}

impl GenomeKind {
    /// Все восемь геномов в каноническом порядке.
    pub const ALL: [GenomeKind; 8] = [
        GenomeKind::Character,
        GenomeKind::Plot,
        GenomeKind::World,
        GenomeKind::Npc,
        GenomeKind::Rear,
        GenomeKind::Intel,
        GenomeKind::Antagonist,
        GenomeKind::Mission,
    ];
}

/// Один геном: машина состояний с памятью мутаций (гл. 5.4: «шрамы»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Genome {
    /// Вид генома.
    pub kind: GenomeKind,
    /// Текущее состояние (позиция на оси мутаций).
    pub state: i32,
    /// Число пережитых мутаций — «шрамы» генома.
    pub scars: u32,
}

impl Genome {
    /// Новый геном в нейтральном состоянии.
    #[must_use]
    pub fn new(kind: GenomeKind) -> Self {
        Self {
            kind,
            state: 0,
            scars: 0,
        }
    }

    /// Мутация от решения игрока: сдвиг состояния, шрам остаётся навсегда.
    pub fn mutate(&mut self, delta: i32) {
        self.state = self.state.saturating_add(delta);
        self.scars = self.scars.saturating_add(delta.unsigned_abs());
    }
}
