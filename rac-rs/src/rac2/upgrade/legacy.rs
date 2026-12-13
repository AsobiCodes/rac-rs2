//! Original Arsenal Mastery can advance its threshold before publishing the
//! badge, and can disable badges entirely. Mirror tiers_data.luau on XP gains.
use super::catalog::Weapon;
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Settings {
    off: bool,
    changes: bool,
    all: bool,
    mega: bool,
    floor: u8,
}
impl Settings {
    pub fn read(m: &rac_engine::omni::live_settings::Loaded) -> Self {
        let value = |k: &str| {
            m.settings
                .iter()
                .find(|j| j.get("key").and_then(|v| v.str()) == Some(k))
                .and_then(|j| j.get("value")?.str())
                .unwrap_or("")
        };
        Self {
            off: value("scene") == "off",
            changes: value("scene") == "v3",
            all: value("level_cap") == "all8",
            mega: value("mega") == "level",
            floor: value("start_level")
                .get(1..)
                .and_then(|n| n.parse().ok())
                .unwrap_or(1),
        }
    }
    pub fn rank(self, slot: u32, xp: u32, challenge: bool) -> u8 {
        let curve = curve(slot);
        let mut rank = 1;
        for (i, &v) in curve
            .iter()
            .enumerate()
            .take(if challenge || self.all { 7 } else { 4 })
        {
            let at = if i >= 2 && self.all {
                curve[1] + (v - curve[1]) * 2 / 5
            } else {
                v
            };
            if xp < at {
                break;
            }
            rank += 1;
        }
        rank.max(self.floor.min(8))
    }
    pub fn target(self, w: &Weapon, rank: u8, current: usize, challenge: bool) -> Option<usize> {
        if self.off {
            return None;
        }
        let mut next = current;
        let evo = w.forms.len() == 4 || w.slot == 9;
        if evo && rank >= 3 {
            next = next.max(1);
        }
        if challenge && w.slot != 9 && w.slot != 10 && w.forms.len() > 1 {
            if self.mega && rank >= 6 {
                next = next.max(if evo { 2 } else { 1 });
            }
            if evo && rank >= 8 && next >= 2 {
                next = 3;
            }
        }
        (!self.changes || next != current).then_some(next)
    }
}
#[rustfmt::skip]
fn curve(slot:u32)->[u32;7] {
    match slot {
        30 => [3600, 8960, 24000, 54000, 143600, 220400, 310000],
        42 => [2600, 6400, 21400, 51400, 185800, 301000, 435400],
        23 => [1900, 4800, 19800, 49800, 99100, 141300, 190600],
        22 => [5100, 12800, 27800, 57800, 113800, 161800, 217800],
        45 => [5800, 14400, 29400, 59400, 126600, 184200, 251400],
        26 => [9600, 24000, 48000, 72000, 150400, 217600, 296000],
        41 => [9600, 24000, 48000, 72000, 139200, 196800, 264000],
        16 => [11500, 28800, 57600, 86400, 142400, 190400, 246400],
        32 => [12800, 32000, 64000, 96000, 185600, 262400, 352000],
        24 => [13400, 33600, 67200, 100800, 219500, 321300, 440000],
        31 => [15400, 38400, 76800, 115200, 160000, 198400, 243200],
        29 => [17900, 44800, 84800, 124800, 164800, 199100, 239100],
        37 => [21800, 54400, 94400, 134400, 175600, 210900, 252000],
        28 => [25000, 67200, 107200, 147200, 200500, 246200, 299600],
        25 => [25000, 112000, 168000, 224000, 280000, 328000, 384000],
        27 => [25000, 128000, 192000, 256000, 300800, 339200, 384000],
        9 => [25000, 80000, 120000, 160000, 188000, 212000, 240000],
        12 => [2400, 6000, 21000, 51000, 107000, 155000, 211000],
        14 => [2400, 6000, 21000, 51000, 107000, 155000, 211000],
        17 => [2400, 6000, 21000, 51000, 107000, 155000, 211000],
        18 => [2400, 6000, 21000, 51000, 107000, 155000, 211000],
        53 => [2400, 6000, 21000, 51000, 107000, 155000, 211000],
        43 => [8000, 20000, 40000, 65000, 121000, 169000, 225000],
        44 => [8000, 20000, 40000, 65000, 121000, 169000, 225000],
        10 => [1200, 3000, 6000, 12000, 20000, 30000, 45000],
        _=>[u32::MAX;7],
    }
}
#[test]
fn upgrade_r2_legacy() {
    let lancer = &super::catalog::WEAPONS[0];
    let all = Settings {
        all: true,
        ..Default::default()
    };
    assert_eq!(all.rank(30, 14976, false), 4);
    assert_eq!(all.target(lancer, 2, 0, false), Some(0));
    let changes = Settings {
        changes: true,
        ..all
    };
    assert_eq!(changes.target(lancer, 2, 0, false), None);
    assert_eq!(changes.target(lancer, 3, 0, false), Some(1));
    assert_eq!(
        Settings { off: true, ..all }.target(lancer, 3, 0, false),
        None
    );
}
