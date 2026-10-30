// Survivor-mode balance, deliberately separate from League's PvP numbers.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub hp: f32,
    pub ad: f32,
    pub ap: f32,
    pub armor: f32,
    pub mr: f32,
    pub haste: f32,
    pub speed: f32,
    pub attack_speed: f32,
    pub crit: f32,
    pub lethality: f32,
    pub pen: f32,
    pub lifesteal: f32,
}
impl Default for Stats {
    fn default() -> Self {
        Self {
            hp: 650.,
            ad: 58.,
            ap: 0.,
            armor: 24.,
            mr: 24.,
            haste: 0.,
            speed: 3.4,
            attack_speed: 1.,
            crit: 0.,
            lethality: 0.,
            pen: 0.,
            lifesteal: 0.,
        }
    }
}
pub const ITEM_IDS: [u32; 16] = [
    3089, 4645, 3157, 3031, 3072, 3036, 3142, 6692, 6694, 3083, 3075, 3068, 3047, 3006, 3020, 3111,
];
pub fn price(id: u32) -> u32 {
    match id {
        3047 | 3006 | 3020 | 3111 => 100,
        3089 | 3031 => 300,
        3072 | 3083 => 250,
        _ => 220,
    }
}
pub fn stats(
    champ: usize,
    build: usize,
    level: u32,
    inventory: &[u32],
    bonuses: &[u32; 7],
) -> Stats {
    let mut s = Stats::default();
    match champ {
        1 => {
            s.hp = 780.;
            s.armor = 32.;
            s.ad = 65.;
        }
        2 => {
            s.ap = 12.;
            s.speed = 3.6;
        }
        3 => {
            s.ad = 64.;
            s.attack_speed = 0.9;
        }
        4 => {
            s.hp = 720.;
            s.ad = 62.;
        }
        5 => {
            s.ap = 22.;
            s.hp = 620.;
        }
        _ => {}
    }
    match build {
        0 => s.ap += 25.,
        1 => {
            s.ad += 12.;
            s.attack_speed += 0.1;
        }
        2 => {
            s.lethality += 15.;
            s.ad += 8.;
        }
        _ => {
            s.hp += 180.;
            s.armor += 18.;
            s.mr += 18.;
        }
    }
    s.hp += (level - 1) as f32 * 24.;
    s.ad += (level - 1) as f32 * 2.2;
    s.ap += bonuses[0] as f32 * 22.;
    s.ad += bonuses[1] as f32 * 10.;
    s.hp += bonuses[2] as f32 * 130.;
    s.armor += bonuses[3] as f32 * 15.;
    s.mr += bonuses[3] as f32 * 12.;
    s.haste += bonuses[4] as f32 * 12.;
    s.lethality += bonuses[5] as f32 * 12.;
    s.crit += bonuses[6] as f32 * 0.12;
    for id in inventory {
        match id {
            3089 => s.ap += 100.,
            4645 => {
                s.ap += 75.;
                s.pen += 15.;
            }
            3157 => {
                s.ap += 65.;
                s.armor += 40.;
            }
            3031 => {
                s.ad += 65.;
                s.crit += 0.25;
            }
            3072 => {
                s.ad += 65.;
                s.lifesteal += 0.15;
            }
            3036 => {
                s.ad += 35.;
                s.crit += 0.25;
            }
            3142 => {
                s.ad += 45.;
                s.lethality += 22.;
                s.speed += 0.25;
            }
            6692 => {
                s.ad += 50.;
                s.haste += 15.;
            }
            6694 => {
                s.ad += 40.;
                s.haste += 20.;
                s.lethality += 10.;
            }
            3083 => {
                s.hp += 650.;
            }
            3075 => {
                s.hp += 300.;
                s.armor += 65.;
            }
            3068 => {
                s.hp += 400.;
                s.armor += 45.;
            }
            3047 => {
                s.armor += 30.;
                s.speed += 0.45;
            }
            3006 => {
                s.attack_speed += 0.35;
                s.speed += 0.45;
            }
            3020 => {
                s.pen += 15.;
                s.speed += 0.45;
            }
            3111 => {
                s.mr += 30.;
                s.speed += 0.45;
            }
            _ => {}
        }
    }
    if inventory.contains(&3089) {
        s.ap *= 1.3;
    }
    s.crit = s.crit.min(0.85);
    s
}
pub fn damage(raw: f32, magic: bool, armor: f32, mr: f32, s: &Stats, percent_pen: bool) -> f32 {
    let resist = if magic {
        (mr - s.pen).max(0.)
    } else {
        (armor * if percent_pen { 0.65 } else { 1. } - s.lethality).max(0.)
    };
    raw.max(0.) * 100. / (100. + resist)
}
pub fn can_buy(inventory: &[u32], gold: u32, id: u32) -> bool {
    ITEM_IDS.contains(&id)
        && inventory.len() < 6
        && !inventory.contains(&id)
        && gold >= price(id)
        && (!matches!(id, 3047 | 3006 | 3020 | 3111)
            || !inventory
                .iter()
                .any(|i| matches!(i, 3047 | 3006 | 3020 | 3111)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn penetration_never_increases_resistance() {
        let mut s = Stats::default();
        let a = damage(100., false, 50., 50., &s, false);
        s.lethality = 25.;
        assert!(damage(100., false, 50., 50., &s, false) > a);
        assert_eq!(damage(100., false, 0., 0., &s, false), 100.);
    }
    #[test]
    fn magic_does_not_scale_from_lethality() {
        let mut s = Stats::default();
        let a = damage(100., true, 50., 50., &s, false);
        s.lethality = 100.;
        assert_eq!(a, damage(100., true, 50., 50., &s, false));
    }
    #[test]
    fn deathcap_applies_once_after_all_items() {
        let s = stats(0, 1, 1, &[3089, 4645], &[0; 7]);
        assert!((s.ap - 227.5).abs() < 0.01);
    }
    #[test]
    fn purchases_respect_slots_budget_duplicates_and_boots() {
        assert!(!can_buy(&[], 99, 3006));
        assert!(can_buy(&[], 100, 3006));
        assert!(!can_buy(&[3006], 200, 3047));
        assert!(!can_buy(&[3031], 500, 3031));
        assert!(!can_buy(&[3089, 4645, 3157, 3031, 3072, 3036], 1000, 3142));
        assert!(!can_buy(&[], 1000, 999));
    }
    #[test]
    fn tank_and_ad_have_distinct_stats() {
        let tank = stats(0, 3, 1, &[], &[0; 7]);
        let ad = stats(0, 1, 1, &[], &[0; 7]);
        assert!(tank.hp > ad.hp && tank.armor > ad.armor && ad.ad > tank.ad);
    }
}
