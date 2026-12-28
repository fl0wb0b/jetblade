//! Cup-lokale Startliste. Nur die Zuordnung zum laufenden Rennen verwendet
//! dessen unveränderliche Ship-Slots. Die Rangliste selbst enthält Fahrer.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Driver {
    Player(usize),
    Ai(u8),
}

#[derive(Clone, Copy)]
struct Rival {
    driver: Driver,
    craft: usize,
}

#[derive(Default)]
pub(super) struct Grid {
    roster: Vec<Rival>,
    start: Vec<Driver>,
    next: Vec<Driver>,
}

impl Grid {
    // Race::update_order hat Gleichstände und Ausfälle bereits aufgelöst.
    // Nur vollständige Permutationen übernehmen, vor der Punkteverbuchung.
    pub(super) fn finish(&mut self, r: &Race) -> bool {
        let n = CRAFTS.len();
        if self.start.len() != n || r.ships.len() != n || r.order.len() != n {
            return false;
        }
        let mut next = Vec::with_capacity(n);
        for (place, &slot) in r.order.iter().enumerate() {
            let Some(&driver) = self.start.get(slot) else {
                return false;
            };
            if r.ships[slot].place != place + 1 || next.contains(&driver) {
                return false;
            }
            next.push(driver);
        }
        self.next = next;
        true
    }

    pub(super) fn advance(&mut self) {
        self.start = std::mem::take(&mut self.next);
    }
}

impl Cup {
    pub(super) fn new(id: usize) -> Self {
        Self {
            id,
            race: 0,
            points: [0; 30],
            tries: 3,
            history: vec![],
            counted: false,
            grid: Grid::default(),
        }
    }
}

pub(super) fn build(
    rng: &mut Rng,
    mode: Mode,
    demo: bool,
    save: &Save,
    humans: usize,
    cup: Option<&mut Cup>,
) -> Vec<Entry> {
    let mut cup = cup.filter(|_| mode == Mode::Cup && !demo);
    let mine = &save.craft[..humans];
    let register = || {
        (0..CRAFTS.len())
            .filter(|c| !mine.contains(c))
            .enumerate()
            .map(|(serial, craft)| Rival {
                driver: Driver::Ai(serial as u8),
                craft,
            })
            .collect::<Vec<_>>()
    };
    // Einmalige Meldeliste vor der ersten Auslosung. Die Startnummer
    // bleibt beim Fahrer, auch wenn seine Position mehrfach wechselt.
    let mut others = if let Some(c) = cup.as_deref_mut() {
        if c.grid.roster.is_empty() {
            c.grid.roster = register();
        }
        c.grid.roster.clone()
    } else {
        register()
    };
    for i in (1..others.len()).rev() {
        others.swap(i, (rng.next() * (i + 1) as f32) as usize);
    }
    let mut entries = Vec::with_capacity(CRAFTS.len());
    if mode != Mode::Time || demo {
        // Unveränderte Stärke- und Tuning-Ziehung inkl. RNG-Reihenfolge.
        // Erst nach diesen Ziehungen die tatsächlichen Startplätze zuweisen.
        if let Some(c) = &cup {
            others.sort_by_key(|o| std::cmp::Reverse(c.points[o.craft]));
        }
        let n = others.len();
        for (i, o) in others.iter().enumerate() {
            let skill = 1.0 - i as f32 / n as f32 * 0.9 + rng.range(-0.08, 0.08);
            entries.push(Entry {
                craft: o.craft,
                human: None,
                tune: rng.range(0.2, 0.9),
                skill: skill.clamp(0.0, 1.0),
            });
        }
    }
    let players = mine
        .iter()
        .enumerate()
        .map(|(h, &craft)| Entry {
            craft,
            human: Some(h),
            tune: save.tune[h],
            skill: 0.6,
        })
        .collect();
    let Some(c) = cup else {
        append_players(&mut entries, players);
        return entries;
    };

    let grid = &mut c.grid;
    if grid.start.is_empty() {
        append_players(&mut entries, players);
        grid.start = others
            .iter()
            .take(entries.len() - humans)
            .map(|o| o.driver)
            .chain((0..humans).map(Driver::Player))
            .collect();
        return entries;
    }

    // Bei zwei gleichen Gleitern ist ein KI-Kandidat Reserve. Schon beim
    // ersten Start entscheidet append_players, wer wirklich teilnimmt.
    let mut field: Vec<_> = others
        .into_iter()
        .map(|o| o.driver)
        .zip(entries)
        .chain(
            players
                .into_iter()
                .enumerate()
                .map(|(h, e)| (Driver::Player(h), e)),
        )
        .collect();
    grid.start
        .iter()
        .map(|driver| {
            let i = field
                .iter()
                .position(|(id, _)| id == driver)
                .expect("Fahrer der Cup-Meldeliste");
            field.swap_remove(i).1
        })
        .collect()
}
