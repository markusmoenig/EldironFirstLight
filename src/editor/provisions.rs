//! First Light starter supplies. IDs are stable across library reordering.
use crate::rpg_rules::encounter::*;
pub(super) fn stock(r: &mut Rules) {
    use ItemKind::*;
    for (id, name, icon, kind, power, price) in [
        (10, "Hunting knife", 353, Weapon, 4, 7),
        (11, "Iron hammer", 511, Weapon, 7, 28),
        (12, "War hammer", 511, Weapon, 10, 65),
        (13, "Glass dagger", 353, Weapon, 9, 70),
        (14, "Chain flail", 479, Weapon, 8, 42),
        (15, "Sling stone", 436, Ranged, 4, 6),
        (16, "Fire bomb", 492, Ranged, 11, 65),
        (17, "Linen tunic", 332, Armor, 1, 5),
        (18, "Pilgrim robe", 333, Armor, 2, 9),
        (19, "Leather vest", 673, Armor, 3, 22),
        (20, "Chain shirt", 479, Armor, 5, 54),
        (21, "Plate mail", 679, Armor, 7, 105),
        (22, "Brass buckler", 354, Armor, 4, 28),
        (23, "Hood", 677, Armor, 1, 6),
        (24, "Riding boots", 674, Misc, 1, 8),
        (25, "Gauntlet", 676, Misc, 1, 8),
        (26, "Vault key", 480, Key, 1, 10),
        (27, "Cell key", 480, Key, 1, 4),
        (28, "Iron key", 480, Key, 1, 6),
        (29, "Torch", 643, Torch, 20, 3),
        (30, "Pitch torch", 643, Torch, 50, 7),
        (31, "Grain", 337, Misc, 1, 1),
        (32, "Flour", 444, Misc, 1, 2),
        (33, "Seed pouch", 443, Misc, 1, 2),
        (34, "Milk", 365, Food, 2, 2),
        (35, "Honey", 366, Food, 2, 3),
        (36, "Cheese", 339, Food, 5, 6),
        (37, "Loaf", 424, Food, 5, 5),
        (38, "Honey cake", 340, Food, 9, 12),
        (39, "Biscuit", 338, Food, 3, 2),
        (40, "Raw meat", 342, Misc, 1, 3),
        (41, "Roast", 336, Food, 8, 8),
        (42, "Fish", 397, Food, 3, 3),
        (43, "Fish pie", 423, Food, 10, 12),
        (44, "Feast", 341, Food, 15, 20),
        (45, "Salad", 337, Food, 4, 4),
        (46, "Sun herb", 337, Misc, 1, 3),
        (47, "Empty vial", 432, Misc, 1, 1),
        (48, "Salve", 321, Potion, 4, 4),
        (49, "Greater healing", 429, Potion, 15, 25),
        (50, "Mana elixir", 433, Mana, 10, 20),
        (51, "Ember", 288, Misc, 1, 4),
        (52, "Spirit dust", 444, Misc, 1, 9),
        (53, "Nightshade", 321, Misc, 1, 5),
        (54, "Troll blood", 425, Misc, 1, 7),
        (55, "Lamp oil", 428, Misc, 1, 3),
        (56, "Pitch", 407, Misc, 1, 3),
        (57, "Wood", 395, Misc, 1, 1),
        (58, "Iron chain", 479, Misc, 1, 7),
        (59, "Hook", 286, Misc, 1, 2),
        (60, "Rope", 287, Misc, 1, 3),
        (61, "Grapnel", 286, Misc, 1, 7),
        (62, "Shears", 396, Misc, 1, 6),
        (63, "Silver goblet", 324, Misc, 1, 28),
        (64, "Bone flute", 406, Misc, 1, 17),
        (65, "Old letter", 307, Misc, 1, 1),
        (66, "Ritual scroll", 675, Misc, 1, 14),
        (67, "Herbal", 399, Misc, 1, 15),
        (68, "Book of fire", 400, Misc, 1, 22),
        (69, "Book of shadows", 398, Misc, 1, 26),
        (70, "Codex", 401, Misc, 1, 40),
    ] {
        let mut goods = Goods {
            reagent: matches!(id, 35 | 46 | 47 | 51..=54),
            ..Default::default()
        };
        if kind == Torch {
            goods.reach = if id == 29 { 5 } else { 8 };
            goods.spent = 644;
            goods.lit = 643;
            goods.animated = true;
        }
        if kind == Ranged {
            goods.reach = if id == 15 { 7 } else { 4 };
        }
        if matches!(id, 31 | 34 | 35 | 46 | 53) {
            goods.days = if id == 31 { 2 } else { 1 };
        }
        r.items.insert(
            id,
            Item {
                name: name.into(),
                icon,
                kind,
                power,
                price,
                goods,
            },
        );
    }
    r.items.get_mut(&8).unwrap().goods.reagent = true;
    use Station::*;
    for (id, station, batch, recipe) in [
        (32, Mill, 2, vec![(31, 2)]),
        (37, Stove, 1, vec![(32, 1)]),
        (36, Churn, 1, vec![(34, 2)]),
        (38, Stove, 1, vec![(32, 1), (35, 1), (34, 1)]),
        (39, Stove, 3, vec![(32, 1), (35, 1)]),
        (41, Stove, 1, vec![(40, 1)]),
        (43, Stove, 1, vec![(42, 1), (32, 1)]),
        (44, Stove, 1, vec![(41, 1), (45, 1)]),
        (48, Alchemy, 1, vec![(46, 1), (47, 1)]),
        (49, Alchemy, 1, vec![(46, 2), (35, 1), (47, 1)]),
        (50, Alchemy, 1, vec![(52, 1), (47, 1)]),
        (29, Hand, 1, vec![(57, 1), (55, 1)]),
        (30, Bench, 1, vec![(29, 1), (56, 1)]),
        (61, Bench, 1, vec![(60, 1), (59, 1)]),
        (14, Anvil, 1, vec![(58, 1), (11, 1)]),
        (16, Alchemy, 1, vec![(51, 1), (55, 1), (47, 1)]),
    ] {
        let g = &mut r.items.get_mut(&id).unwrap().goods;
        g.station = station;
        g.yield_count = batch;
        g.recipe = recipe.into_iter().collect();
    }
    for (id, name, icon, hp, dex, mp, weapon, armor, reward, loot) in [
        (4, "Scout", 744, 9, 13, 8, 15, 19, 0, 0),
        (5, "Apothecary", 790, 6, 8, 12, 0, 18, 0, 0),
        (6, "Crypt knight", 747, 14, 8, 2, 11, 20, 60, 28),
        (7, "Goblin", 754, 6, 11, 0, 10, 0, 25, 33),
        (8, "Cave spider", 758, 5, 12, 0, 0, 0, 20, 53),
        (9, "Restless spirit", 798, 7, 10, 9, 0, 0, 40, 52),
        (10, "Horned beast", 806, 15, 9, 0, 0, 0, 75, 40),
        (11, "Dragon", 760, 25, 14, 15, 0, 0, 180, 51),
    ] {
        let mut a = r.actors[&1].clone();
        a.name = name.into();
        a.icon = icon;
        a.attributes = [hp, dex, mp];
        a.gold = 0;
        a.reward = reward;
        a.profile = Profile {
            undead: matches!(id, 6 | 9),
            loot,
            amount: [1, 2],
            gold: reward / 5,
            ..Default::default()
        };
        a.inventory = [weapon, armor]
            .into_iter()
            .filter(|&i| i != 0)
            .map(|i| (i, 1))
            .collect();
        a.spells.clear();
        if mp >= 8 {
            a.spells.insert(if id <= 5 { 1 } else { 2 });
        }
        a.reaction = if id <= 5 {
            Reaction::Friendly
        } else {
            Reaction::Hostile
        };
        a.routine = if id <= 5 {
            Routine::Stationary
        } else {
            Routine::Guard
        };
        r.actors.insert(id, a);
    }
    for (n, name, effect, power, mana, radius, duration) in [
        (101, "Greater heal", Magic::Heal, 16, 7, 0, 0),
        (102, "Greater light", Magic::Light, 36, 5, 0, 0),
        (103, "Poison wind", Magic::Poison, 3, 7, 3, 8),
        (104, "Jinx", Magic::Confuse, 4, 7, 2, 4),
        (105, "Deep sleep", Magic::Sleep, 5, 9, 2, 5),
        (106, "Ice lance", Magic::Strike, 12, 5, 0, 0),
        (107, "Fire storm", Magic::Strike, 9, 10, 3, 0),
        (108, "Mass fear", Magic::Fear, 4, 8, 2, 4),
        (109, "Stone shield", Magic::Shield, 14, 7, 0, 0),
    ] {
        let mut s = r.spells[&2].clone();
        s.name = name.into();
        s.effect = effect;
        s.power = power;
        s.mana = mana;
        s.radius = radius;
        s.duration = duration;
        s.range = 7;
        s.level = 2;
        r.spells.insert(n, s);
    }
}
