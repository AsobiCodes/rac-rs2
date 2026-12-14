//! Observe committed progression without writing the inventory, XP or scene state.
use super::{
    catalog::{Weapon, WEAPONS},
    Award,
};
use crate::disc_usa::va;
use crate::modern_grid::{rd, rd16, rd8, OWNED};
use crate::modern_grid_extra::{NG_FLAG, XP};
use crate::modern_vendor::SLOT_MAP;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Source {
    #[default]
    Retail,
    Mastery,
    Legacy(super::legacy::Settings),
}

#[derive(Default, Clone, Copy)]
struct Sample {
    xp: u32,
    form: usize,
}

#[derive(Default)]
pub(super) struct Tracker {
    last: [Option<Sample>; 25],
    mode: Option<u32>,
    level: Option<i32>,
    source: Source,
    pending: [Option<(u64, Award)>; 25],
    ready: std::collections::VecDeque<Award>,
    previous_field: u64,
    held: Option<u32>,
    card_slot: Option<u32>,
    gap: u8,
    next_poll: u64,
}

impl Weapon {
    // Match levels.luau including its nearest-hundred intermediate levels
    // and the Mega requirement before level six.
    fn mastery(&self, s: Sample, challenge: bool) -> u8 {
        let v = self.xp.clamp(6000, 60000);
        let m = if self.ultra == 0 {
            160000
        } else {
            self.ultra.max(2 * v)
        };
        let rounded = |n: u32| (n + 5000) / 10000 * 100;
        let mut level = 1;
        for pct in [12, 30, 60] {
            if s.xp >= rounded(pct * v) {
                level += 1;
            }
        }
        if s.xp < v {
            return level;
        }
        let unlocked = match self.forms.len() {
            4 => s.form >= 2,
            2 if self.slot != 9 => s.form >= 1,
            _ => true,
        };
        if !challenge || !unlocked {
            return 5;
        }
        let mut level = 5;
        for pct in [15, 35, 60, 80, 100] {
            if s.xp >= rounded(100 * v + pct * (m - v)) {
                level += 1;
            }
        }
        level
    }

    fn rank(&self, s: Sample, source: Source, challenge: bool) -> u8 {
        match source {
            Source::Mastery if self.slot != 10 => self.mastery(s, challenge),
            Source::Legacy(options) => options.rank(self.slot, s.xp, challenge),
            _ => s.form as u8 + 1,
        }
    }

    fn award(&self, form: usize, from: u8, to: u8) -> Option<Award> {
        let &(_, class, name) = self.forms.get(form)?;
        (to > from).then_some(Award {
            slot: self.slot,
            class,
            name,
            levels: [from, to],
        })
    }
}

impl Tracker {
    fn source(&mut self, field: u64) -> Source {
        if !crate::mods_omni::mods_running() {
            self.next_poll = 0;
            return Source::Retail;
        }
        if field < self.next_poll {
            return self.source;
        }
        self.next_poll = field + 50;
        rac_engine::omni::live_settings::loaded()
            .iter()
            .find_map(|m| match m.id.as_str() {
                "arsenal-mastery-2016" => Some(Source::Mastery),
                "arsenal-mastery" => Some(Source::Legacy(super::legacy::Settings::read(m))),
                _ => None,
            })
            .unwrap_or_default()
    }

    pub(super) fn field(&mut self, ram: &[u8], field: u64, level: i32, mode: Option<u32>) {
        let source = self.source(field);
        self.sample(ram, field, level, mode, source);
    }

    pub(super) fn next(&mut self) -> Option<Award> {
        self.ready.pop_front()
    }

    pub(super) fn discard(&mut self) {
        self.ready.clear();
        self.pending.fill(None);
    }

    fn enqueue(&mut self, award: Award) {
        if !self
            .ready
            .iter()
            .any(|a| a.slot == award.slot && a.levels == award.levels)
        {
            self.ready.push_back(award);
        }
    }

    fn same_save(&mut self, ram: &[u8]) -> bool {
        use crate::omni_bind::card;
        let current = rd16(ram, va(card::CURRENT));
        self.card_slot.replace(current) == Some(current)
            && !card::is_loading(rd(ram, va(card::STATE)))
            && !card::is_loading(rd(ram, va(card::CMD)))
    }

    fn sample(&mut self, ram: &[u8], field: u64, level: i32, mode: Option<u32>, source: Source) {
        let rewind = field < self.previous_field;
        self.previous_field = field;
        let same =
            self.same_save(ram) && !rewind && self.level == Some(level) && self.source == source;
        if same && mode.is_none() && self.gap < 2 {
            self.gap += 1;
            return;
        }
        self.gap = 0;
        // Original Mastery holds its unshown award while the player is in
        // these menus. Keep only unchanged inventory entries on resume.
        if same && matches!(mode, Some(3 | 5)) && matches!(source, Source::Legacy(_)) {
            return;
        }
        if !same || !matches!(mode, Some(0 | 8)) {
            self.last.fill(None);
            self.discard();
            self.mode = None;
            self.held = None;
        }
        self.level = Some(level);
        self.source = source;
        let Some(mode @ (0 | 8)) = mode else { return };
        let old_mode = self.mode.replace(mode);
        let challenge = rd8(ram, va(NG_FLAG)) != 0;
        let (owned, map, xp) = (va(OWNED), va(SLOT_MAP), va(XP));
        let entered = mode == 8 && old_mode == Some(0);
        let word = rd(ram, va(crate::omni_bind::computed::HELD));
        let held = if entered {
            u32::try_from(crate::omni_bind::computed::in_hand(ram))
                .ok()
                .or_else(|| WEAPONS.iter().any(|w| w.slot == word).then_some(word))
                .or(self.held)
        } else {
            None
        };
        if mode == 0 {
            self.held = Some(word);
        }
        for (i, w) in WEAPONS.iter().enumerate() {
            let last = &mut self.last[i];
            let slot = w.slot;
            let id = rd8(ram, map + slot);
            let Some(form) = w
                .forms
                .iter()
                .position(|f| f.0 == id && (slot == 10 || rd8(ram, owned + slot) != 0))
            else {
                *last = None;
                self.pending[i] = None;
                continue;
            };
            let s = Sample {
                form,
                xp: rd(ram, xp + 4 * slot),
            };
            let Some(prev) = last.replace(s) else {
                continue;
            };
            if s.xp < prev.xp || s.form < prev.form {
                self.pending[i] = None;
                continue;
            }
            // Legacy tiers can wait indefinitely for the player to equip the
            // item and stand still. Tie the reveal to its actual mode-8 edge.
            let matches_scene = entered
                && (held == Some(slot)
                    || (!matches!(source, Source::Legacy(_)) && matches!(slot, 9 | 31 | 45)));
            if let Some((at, award)) = self.pending[i] {
                if matches_scene
                    || (!matches!(source, Source::Legacy(_))
                        && (s.form > prev.form || field.saturating_sub(at) > 6))
                {
                    self.pending[i] = None;
                    self.enqueue(award);
                    if s.xp == prev.xp {
                        continue;
                    }
                }
            }
            // Mode 8 can still credit a helper. Ignore the scene's own
            // form commit, but preserve independent XP gains.
            if (old_mode != Some(0) && s.xp <= prev.xp)
                || (s.xp == prev.xp && s.form == prev.form && !entered)
            {
                continue;
            }
            let from = w.rank(prev, source, challenge);
            let to = w.rank(s, source, challenge);
            if let Source::Legacy(options) = source {
                if s.xp > prev.xp && to > from {
                    if let Some(target) = options.target(w, to, prev.form, challenge) {
                        let start = self.pending[i].map_or(from, |(_, a)| a.levels[0]);
                        if let Some(grant) = w.award(target.max(form), start, to) {
                            if slot == 10 || matches_scene {
                                self.enqueue(grant);
                            } else {
                                self.pending[i] = Some((field, grant));
                            }
                        }
                    }
                }
                continue;
            }
            if form > prev.form && s.xp >= prev.xp {
                if let Some(a) = w.award(form, from, to) {
                    self.enqueue(a);
                }
                continue;
            }
            if form != prev.form || s.xp < prev.xp {
                continue;
            }
            let mut due = false;
            if form + 1 < w.forms.len() && (entered || to > from) {
                if let Some(record) = crate::omni_dyn_items::record(ram, id) {
                    let threshold = rd(ram, record + 0x6c);
                    due = threshold > 0
                        && s.xp / 32 >= threshold
                        && rd16(ram, record + 0x4a) == w.forms[form + 1].0;
                }
            }
            if due {
                let rank = match source {
                    Source::Mastery if form == 0 => 5,
                    Source::Mastery => 10,
                    _ => to.max(from + 1),
                };
                if matches_scene {
                    if let Some(a) = w.award(form + 1, from.min(rank - 1), rank) {
                        self.enqueue(a);
                    }
                } else if to > from {
                    self.pending[i] = w.award(form + 1, from, rank).map(|a| (field, a));
                }
            } else if to > from && s.xp > prev.xp {
                if let Some(a) = w.award(form, from, to) {
                    self.enqueue(a);
                }
            }
        }
    }
}

#[test]
fn upgrade_r2_gains() {
    let mut ram = vec![0; 0x200000];
    let mut tracker = Tracker::default();
    let mut tick = 0;
    let mut step = |slot: u32, id: u8, xp: u32, mode, source| {
        ram[(va(OWNED) + slot) as usize] = 1;
        ram[(va(SLOT_MAP) + slot) as usize] = id;
        let addr = (va(XP) + 4 * slot) as usize;
        ram[addr..addr + 4].copy_from_slice(&xp.to_le_bytes());
        tick += 1;
        tracker.sample(&ram, tick, 1, Some(mode), source);
        tracker.next()
    };
    use Source::*;
    assert!(step(44, 44, 2399, 0, Mastery).is_none());
    let a = step(44, 44, 2400, 0, Mastery).unwrap();
    assert_eq!((a.name, a.levels), ("RYNO II", [1, 2]));
    assert!(step(44, 44, 2400, 0, Mastery).is_none());
    assert!(step(44, 44, 6000, 2, Mastery).is_none());
    assert!(step(44, 44, 6000, 0, Mastery).is_none());
    assert!(step(30, 30, 8960, 0, Retail).is_none());
    let a = step(30, 60, 8960, 0, Retail).unwrap();
    assert_eq!((a.name, a.levels), ("Heavy Lancer", [1, 2]));
    assert!(step(30, 60, 8960, 0, Retail).is_none());
    let w = &WEAPONS[0];
    let s = Sample {
        xp: w.ultra,
        form: 1,
    };
    assert_eq!(w.rank(s, Legacy(Default::default()), false), 5);
    assert_eq!(w.mastery(s, true), 5);
    assert_eq!(w.mastery(Sample { form: 2, ..s }, true), 10);
}
#[cfg(test)]
mod queue_tests {
    use super::*;
    fn set(ram: &mut [u8], slot: u32, xp: u32) {
        ram[(va(OWNED) + slot) as usize] = 1;
        ram[(va(SLOT_MAP) + slot) as usize] = slot as u8;
        let addr = (va(XP) + 4 * slot) as usize;
        ram[addr..addr + 4].copy_from_slice(&xp.to_le_bytes());
    }
    fn hold(ram: &mut [u8], slot: u32) {
        let addr = va(crate::omni_bind::computed::HELD) as usize;
        ram[addr..addr + 4].copy_from_slice(&slot.to_le_bytes());
    }
    #[test]
    fn upgrade_r2_simultaneous_and_busy() {
        let mut ram = vec![0; 0x200000];
        let mut t = Tracker::default();
        for slot in [30, 42, 44] {
            set(&mut ram, slot, 0);
        }
        t.sample(&ram, 1, 1, Some(0), Source::Mastery);
        set(&mut ram, 30, 1100);
        set(&mut ram, 42, 800);
        t.sample(&ram, 2, 1, Some(0), Source::Mastery);
        assert_eq!(t.next().unwrap().slot, 30);
        set(&mut ram, 44, 2400);
        t.sample(&ram, 3, 1, Some(8), Source::Mastery);
        for f in 4..10 {
            t.sample(&ram, f, 1, Some(8), Source::Mastery);
        }
        assert_eq!(t.next().unwrap().slot, 42);
        assert_eq!(t.next().unwrap().slot, 44);
        assert!(t.next().is_none());
        set(&mut ram, 44, 6000);
        t.sample(&ram, 11, 1, Some(0), Source::Mastery);
        assert_eq!(t.ready.len(), 1);
        t.sample(&ram, 12, 2, Some(0), Source::Mastery);
        assert!(t.next().is_none());
    }
    #[test]
    fn upgrade_r2_wait_for_delayed_legacy_scene() {
        let mut ram = vec![0; 0x200000];
        let mut t = Tracker::default();
        let source = Source::Legacy(Default::default());
        hold(&mut ram, 30);
        for slot in [30, 42] {
            set(&mut ram, slot, 0);
        }
        t.sample(&ram, 1, 1, Some(0), source);
        set(&mut ram, 30, 3600);
        set(&mut ram, 42, 2600);
        for (f, mode) in [(2, 0), (10, 3), (101, 0), (153, 5), (220, 0)] {
            t.sample(&ram, f, 1, Some(mode), source);
            assert!(t.next().is_none());
        }
        t.sample(&ram, 221, 1, Some(8), source);
        assert_eq!(t.next().unwrap().slot, 30);
        t.sample(&ram, 222, 1, Some(8), source);
        assert!(t.next().is_none());
        hold(&mut ram, 42);
        t.sample(&ram, 223, 1, Some(0), source);
        t.sample(&ram, 400, 1, Some(8), source);
        assert_eq!(t.next().unwrap().slot, 42);
        assert!(t.next().is_none());
    }

    #[test]
    fn upgrade_r2_no_pending_after_loading_or_changing_slot() {
        use crate::omni_bind::card;
        for (addr, value) in [(card::CURRENT, 1), (card::STATE, 0xe), (card::CMD, 0xd)] {
            let mut ram = vec![0; 0x200000];
            let mut t = Tracker::default();
            let source = Source::Legacy(Default::default());
            hold(&mut ram, 30);
            set(&mut ram, 30, 0);
            t.sample(&ram, 1, 1, Some(0), source);
            set(&mut ram, 30, 3600);
            t.sample(&ram, 2, 1, Some(0), source);
            assert!(t.pending.iter().any(Option::is_some));
            ram[va(addr) as usize] = value;
            t.sample(&ram, 3, 1, Some(3), source);
            ram[va(addr) as usize] = 0;
            t.sample(&ram, 4, 1, Some(0), source);
            t.sample(&ram, 5, 1, Some(8), source);
            assert!(t.next().is_none());
        }
    }
}
