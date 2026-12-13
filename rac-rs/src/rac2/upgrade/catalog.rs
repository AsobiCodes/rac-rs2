//! Inventory chains and Arsenal Mastery 2016's base thresholds, in grid slot order.
//! Class IDs are shared across the three discs. Look up live records separately.
pub(super) struct Weapon {
    pub slot: u32,
    pub xp: u32,
    pub ultra: u32,
    pub forms: &'static [(u32, u32, &'static str)],
}
#[rustfmt::skip]
pub(super) static WEAPONS: &[Weapon] = &[
    Weapon {slot:30, xp:8960, ultra:256000, forms:&[(30, 0x5d2, "Lancer"), (60, 0xc05, "Heavy Lancer"), (79, 0xc05, "Mega Heavy Lancer"), (80, 0xc05, "Ultra Heavy Lancer")]},
    Weapon {slot:42, xp:6400, ultra:384000, forms:&[(42, 0xce3, "Gravity Bomb"), (71, 0xa5a, "Mini-Nuke"), (81, 0xa5a, "Mega Mini-Nuke"), (82, 0xa5a, "Ultra Mini-Nuke")]},
    Weapon {slot:23, xp:4800, ultra:140800, forms:&[(23, 0x5cb, "Pulse Rifle"), (66, 0xc04, "Vaporizer"), (87, 0xc04, "Mega Vaporizer"), (88, 0xc04, "Ultra Vaporizer")]},
    Weapon {slot:22, xp:12800, ultra:160000, forms:&[(22, 0x879, "Chopper"), (65, 0xaf6, "Multi-Star"), (83, 0xaf6, "Mega Multi-Star"), (84, 0xaf6, "Ultra Multi-Star")]},
    Weapon {slot:45, xp:14400, ultra:192000, forms:&[(45, 0xa5c, "Shield Charger"), (77, 0x1192, "Tesla Barrier"), (107, 0x1192, "Mega Tesla Barrier"), (108, 0x1192, "Ultra Tesla Barrier")]},
    Weapon {slot:26, xp:24000, ultra:224000, forms:&[(26, 0x5d1, "Blitz Gun"), (68, 0xaf1, "Blitz Cannon"), (91, 0xaf1, "Mega Blitz Cannon"), (92, 0xaf1, "Ultra Blitz Cannon")]},
    Weapon {slot:41, xp:24000, ultra:192000, forms:&[(41, 0xc5a, "Miniturret Glove"), (64, 0xa65, "Megaturret Glove"), (89, 0xa65, "Mega Megaturret"), (90, 0xa65, "Ultra Megaturret")]},
    Weapon {slot:16, xp:28800, ultra:160000, forms:&[(16, 0xa5d, "Sheepinator"), (72, 0xead, "Black Sheepinator"), (109, 0xa5d, "Sheepinator"), (110, 0xead, "Black Sheepinator")]},
    Weapon {slot:32, xp:32000, ultra:256000, forms:&[(32, 0x907, "Spiderbot Glove"), (78, 0xe7a, "Tankbot Glove"), (105, 0xe7a, "Mega Tankbot Glove"), (106, 0xe7a, "Ultra Tankbot Glove")]},
    Weapon {slot:24, xp:33600, ultra:339200, forms:&[(24, 0x5ce, "Seeker Gun"), (67, 0xcee, "HK22 Gun"), (85, 0xcee, "Mega HK22 Gun"), (86, 0xcee, "Ultra HK22 Gun")]},
    Weapon {slot:31, xp:38400, ultra:128000, forms:&[(31, 0xcb2, "Synthenoid"), (61, 0xb02, "Kilonoid"), (93, 0xb02, "Mega Kilonoid"), (94, 0xb02, "Ultra Kilonoid")]},
    Weapon {slot:29, xp:44800, ultra:128000, forms:&[(29, 0x5c9, "Lava Gun"), (63, 0xc59, "Meteor Gun"), (95, 0xc59, "Mega Meteor Gun"), (96, 0xc59, "Ultra Meteor Gun")]},
    Weapon {slot:37, xp:54400, ultra:160000, forms:&[(37, 0xe14, "Bouncer"), (76, 0xe9e, "Heavy Bouncer"), (97, 0xe9e, "Mega Heavy Bouncer"), (98, 0xe9e, "Ultra Heavy Bouncer")]},
    Weapon {slot:28, xp:67200, ultra:256000, forms:&[(28, 0xc4a, "Plasma Coil"), (62, 0x5ca, "Plasma Storm"), (101, 0x5ca, "Mega Plasma Storm"), (102, 0x5ca, "Ultra Plasma Storm")]},
    Weapon {slot:25, xp:112000, ultra:320000, forms:&[(25, 0xa5b, "Hoverbomb Gun"), (70, 0xe2f, "Tetrabomb Gun"), (103, 0xe2f, "Mega Tetrabomb Gun"), (104, 0xe2f, "Ultra Tetrabomb Gun")]},
    Weapon {slot:27, xp:128000, ultra:256000, forms:&[(27, 0x5cf, "Minirocket Tube"), (69, 0x1004, "Megarocket Cannon"), (99, 0x1004, "Mega Mega Rocket"), (100, 0x1004, "Ultra Mega Rocket")]},
    Weapon {slot:9, xp:80000, ultra:0, forms:&[(9, 0xed8, "Clank Zapper"), (73, 0x259, "Clank Shocker")]},
    Weapon {slot:12, xp:6000, ultra:0, forms:&[(12, 0xc0, "Bomb Glove"), (115, 0xc0, "Mega Bomb Glove")]},
    Weapon {slot:14, xp:6000, ultra:0, forms:&[(14, 0xa3, "Visibomb Gun"), (117, 0xa3, "Mega Visibomb")]},
    Weapon {slot:17, xp:6000, ultra:0, forms:&[(17, 0x232, "Decoy Glove"), (118, 0x232, "Mega Decoy")]},
    Weapon {slot:18, xp:6000, ultra:0, forms:&[(18, 0xb1, "Tesla Claw"), (114, 0xb1, "Mega Tesla Claw")]},
    Weapon {slot:53, xp:6000, ultra:0, forms:&[(53, 0xb4, "Walloper"), (116, 0xb4, "Mega Walloper")]},
    Weapon {slot:43, xp:20000, ultra:0, forms:&[(43, 0xec8, "Zodiac")]},
    Weapon {slot:44, xp:20000, ultra:0, forms:&[(44, 0xa67, "RYNO II")]},
    Weapon {slot:10, xp:0, ultra:0, forms:&[(10,0x6000,"OmniWrench"),(74,0x6001,"OmniWrench 10000"),(75,0x6002,"OmniWrench 12000"),(111,0x6003,"Mega OmniWrench"),(112,0x6004,"Mega OmniWrench 10000"),(113,0x6005,"Mega OmniWrench 12000")]},
];
