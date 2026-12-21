//! The humanoid has no baked equipment. Both hands are anchored in finished
//! sheet coordinates, so a reflected pose keeps the weapon on its owner’s hand.
use super::identity::{CLOTH, face};
use super::*;
use crate::rpg_rules::encounter::Garment;
use Gear::*;
const BLUE: Ramp = *b"16jC";
const RED: Ramp = *b"3abq";
const BRASS: Ramp = *b"5goF";

pub(super) fn fabric(kit: Costume) -> Ramp {
    match kit.body {
        Some(Plate) => STEEL,
        Some(Mail) => *b"39rA",
        Some(Leather) => kit.hide(),
        Some(Robe) => *b"39dn",
        None if kit.cut() == Garment::Habit => *b"7yHK",
        _ => CLOTH[kit.look.tunic as usize],
    }
}

fn torso(g: &mut Pen, p: &Pose, kit: Costume) {
    let r = fabric(kit);
    let y = p.bob();
    let w = if p.side { 6 } else { 8 } - i32::from(kit.look.female);
    let l = kit.hide();
    let cut = kit.cut();
    let robe = kit.body == Some(Robe) || matches!(cut, Garment::Gown | Garment::Habit);
    let metal = matches!(kit.body, Some(Plate | Mail));
    let hem = if robe {
        59
    } else if kit.body.is_none() {
        match cut {
            Garment::Vest => 35,
            Garment::Surcoat => 46,
            Garment::Ranger => 38,
            Garment::Apron => 43,
            _ => 40,
        }
    } else {
        39
    };
    for j in 15..=hem {
        let width = match j {
            15..=16 => w - 2,
            17..=22 => w + 1,
            23..=26 => w,
            27..=32 => w - 1,
            _ => w + (j - 33) / 7,
        };
        let width = width - i32::from(kit.look.female && (24..=31).contains(&j));
        g.scale(15, y + j, width, r);
        if j < 29 && !metal {
            g.bar(15, y + j, 5, r[2]);
            g.dot(20, y + j, r[1]);
            if j == 17 || j == 18 {
                g.bar(13, y + j, 5, r[3]);
            }
        }
        if j >= 33 && !metal {
            let fold = (j - 33) / 3;
            for x in [14 - fold, 18 + fold] {
                g.bar(x, y + j, 2, r[2]);
            }
            g.bar(15 - fold, y + j, 2, r[2]);
            g.bar(19, y + j, 2, r[2]);
            g.dot(15 - fold, y + j, r[3]);
            if j == hem {
                g.bar(15 - width, y + j, 3, BLACK);
                g.bar(13, y + j, 3, BLACK);
            }
        }
        if kit.body == Some(Mail) {
            for x in (16 - width..15 + width).step_by(2) {
                g.dot(x + j % 2, y + j, if j % 3 == 0 { b'A' } else { b'9' });
            }
        }
        if j >= 33 {
            for x in [11 - (j - 33) / 8, 17, 20 + (j - 33) / 9] {
                g.dot(x, y + j, r[0]);
            }
            if robe {
                g.bar(14, y + j, 2, b'o');
                g.dot(16, y + j, b'5');
            }
        }
    }
    if metal {
        if kit.body == Some(Plate) {
            for j in 0..3 {
                let a = y + 22 + j * 3;
                g.line((16 - w, a), (15, a + 2), b'9');
                g.line((15, a + 2), (14 + w, a), b'3');
                g.line((16 - w, a - 1), (12, a), b'K');
            }
            g.stamp(11, y + 18, &[" KAAAAr", "AArrr99", "Ar r9", "r"]);
        }
        g.bar(16 - w, y + hem - 1, 2 * w - 1, b'A');
    } else {
        for j in 0..12 {
            let x = if p.rear {
                19 - j * 3 / 4
            } else {
                11 + j * 3 / 4
            };
            g.bar(x, y + 17 + j, 4, BLACK);
            g.dot(x, y + 17 + j, l[2]);
            g.dot(x + 1, y + 17 + j, l[1]);
            g.dot(x + 2, y + 17 + j, l[0]);
            if kit.body.is_none() && !p.rear && cut == Garment::Travel {
                g.bar(20 - j * 3 / 4, y + 17 + j, 3, l[0]);
                g.bar(
                    20 - j * 3 / 4,
                    y + 17 + j,
                    2,
                    l[if j % 4 == 1 { 2 } else { 1 }],
                );
            }
        }
        if !p.rear {
            g.motif(13 + p.turn(), y + 16, r, &["433332", " 3322", "  21"])
        }
    }
    let center = 15 + p.turn();
    match cut {
        Garment::Gown | Garment::Habit => {
            for j in 19..29 {
                g.bar(center - 4, y + j, 9, r[1]);
                g.bar(center - 2, y + j, 4, r[2]);
                g.dot(center - 3, y + j, r[3]);
            }
            if !p.rear && cut == Garment::Habit {
                g.stamp(
                    center - 2,
                    y + 21,
                    &["  aa", "  aa", "aaaaaa", "aaaaaa", "  aa", "  aa", "  aa"],
                );
            } else {
                g.plate(center, y + 21, 2, 2, BRASS);
            }
            for j in 34..hem {
                g.bar(center - 1, y + j, 2, r[2]);
                g.dot(center + 1, y + j, l[2]);
                g.bar(12 - (j - 34) / 6, y + j, 2, r[3]);
            }
            g.bar(5, y + hem - 2, 21, l[2]);
        }
        Garment::Ranger => {
            for j in 0..6 {
                let w = 8 - j;
                g.bar(15 - w, y + 17 + j, 2 * w + 1, r[if j < 2 { 2 } else { 1 }]);
                g.bar(15 - w, y + 17 + j, w, r[3]);
            }
            if !p.rear {
                g.motif(center + 1, y + 19, BRASS, &[" 33", "3412", " 21"]);
            }
        }
        Garment::Surcoat => {
            for j in 19..hem {
                g.bar(center - 4, y + j, 9, r[2]);
                g.bar(center - 4, y + j, 2, r[3]);
                g.dot(center + 4, y + j, b'o');
            }
            g.motif(
                center - 3,
                y + 21,
                BRASS,
                &[
                    "   4", "  343", " 34 33", "34 1 33", " 33 32", "  322", "   2",
                ],
            );
        }
        Garment::Apron if !p.rear => {
            for j in 21..43 {
                let w = if j < 27 { 4 } else { 6 };
                g.bar(center - w, y + j, 2 * w, l[1]);
                g.bar(center - w, y + j, 3, l[2]);
                g.dot(center + w - 1, y + j, l[0]);
            }
            for d in [-1, 1] {
                g.bar(center + d * 4 - 1, y + 21, 2, b'E');
                g.bar(center + d * 4 - 1, y + 22, 2, b'o');
            }
            g.bar(center - 4, y + 34, 8, l[0]);
        }
        Garment::Vest => {
            for j in 18..29 {
                g.bar(center - 5, y + j, 10, l[1]);
                g.bar(center - 1, y + j, 2, l[0]);
                if j % 3 == 1 {
                    g.dot(center + 1, y + j, b'x')
                }
            }
        }
        _ => (),
    }
    for (j, c) in [BLACK, l[1], l[0], BLACK].into_iter().enumerate() {
        g.bar(15 - w, y + 29 + j as i32, 2 * w + 1, c)
    }
    if !p.rear {
        g.stamp(
            14 + p.turn() * 2,
            y + 29,
            &["FFxxo", "E038x", "x038o", "ooooo"],
        )
    }
    g.motif(
        9 - p.turn(),
        y + 31,
        l,
        &["02220", "03330", "02020", " 110"],
    );
}

fn boot(g: &mut Pen, p: &Pose, k: Costume, side: i32) {
    let stride = p.walk * side * if p.side { 7 } else { 4 };
    let w = if p.side { 2 } else { 4 };
    let hip = 15 + w * side;
    let knee = hip + stride / 2 + p.drop.min(7) + p.turn();
    let foot = hip + stride + side + if p.turn() > 0 && side < 0 { -1 } else { 0 };
    let top = 47 + p.drop / 3;
    let bottom = 59 - if stride < 0 { 3 } else { 0 };
    let l = if k.body == Some(Plate) {
        STEEL
    } else {
        k.hide()
    };
    for y in 33..=bottom {
        let (x, r) = if y <= top {
            (hip + (knee - hip) * (y - 33) / (top - 33), *b"037a")
        } else {
            (knee + (foot - knee) * (y - top) / (bottom - top), l)
        };
        g.bar(x - 3, y, 7, BLACK);
        g.bar(x - 2, y, 5, r[0]);
        g.bar(x - 2, y, 3, r[1]);
        g.bar(x - 2 + (y / 3) % 2, y, 2, r[2]);
        if y == top + 1 || y == top + 2 {
            g.bar(x - 4, y, 9, BLACK);
            g.bar(x - 3, y, 7, l[1]);
            g.bar(x - 2, y, 3, l[2]);
            g.dot(x - 2, y, l[3]);
        } else if y == bottom - 3 || y == top + 3 {
            g.bar(x - 3, y, 7, BLACK);
            g.bar(x - 2, y, 3, l[0]);
        }
    }
    let x = foot - 3 + if p.turn() == 0 { side - 1 } else { 0 };
    g.motif(
        x,
        bottom - 1,
        l,
        &[
            "01222110",
            "013322210",
            "0122221110",
            "0111111110",
            "0000000000",
        ],
    );
}
fn attachment(g: &mut Pen, grip: Grip, kit: Costume, item: Gear, side: bool, rear: bool) {
    let (mut x, y) = grip.pixel;
    // A shield is centered on the forearm. Keep its rim within the cell.
    if matches!(item, Shield | Buckler) {
        let margin = if side {
            4
        } else if item == Buckler {
            6
        } else {
            7
        };
        x = x.clamp(margin, 31 - margin);
    }
    let (s, c) = (grip.degrees as f32).to_radians().sin_cos();
    let at = |length: i32, across: i32| {
        let (l, w) = (length as f32, across as f32);
        (
            x + (s * l + c * w).round() as i32,
            y + (-c * l + s * w).round() as i32,
        )
    };
    let stroke = |g: &mut Pen, a, b, w, ink| g.line(at(a, w), at(b, w), ink);
    match item {
        Sword | Knife => {
            let full = if item == Sword { 25 } else { 13 };
            let len = (6..=full)
                .rev()
                .find(|&l| {
                    let (a, b) = at(l + 1, 0);
                    (1..31).contains(&a) && (0..64).contains(&b)
                })
                .unwrap_or(6);
            for (w, ink) in [(-1, BLACK), (0, b'K'), (1, b'r'), (2, BLACK)] {
                stroke(g, 4, len - 1, w, ink)
            }
            stroke(g, len - 2, len + 1, 0, b'M');
            stroke(g, 6, len / 2, 0, b'A');
            g.line(at(3, -4), at(3, 4), BLACK);
            g.line(at(4, -3), at(4, 3), b'o');
            stroke(g, -3, -6, 0, b'8');
            g.plate(at(-6, 0).0, at(-6, 0).1, 2, 1, BRASS);
            g.line(at(-6, -1), at(-6, 1), b'm');
            g.line(at(4, -3), at(4, 0), b'E');
            if !rear {
                g.motif(
                    x - 2,
                    y - 2,
                    kit.skin(),
                    &["12332", "13222", "12232", " 1111"],
                );
            }
        }
        Axe | Hammer | Staff | Flail => {
            let (start, end) = match item {
                Staff => (-25, 24),
                Flail => (-5, 12),
                _ => (-6, 16),
            };
            for (w, ink) in [(-1, b'3'), (0, b'm'), (1, b'8')] {
                stroke(g, start, end, w, ink)
            }
            if item == Staff {
                let (a, b) = at(end, 0);
                g.plate(a, b, 4, 5, BRASS);
                g.plate(a, b, 2, 3, BLUE);
                g.dot(a, b - 1, b'M')
            } else if item == Flail {
                let a = at(end, 0);
                let b = at(end + 7, -5);
                g.line(a, b, b'A');
                g.plate(b.0, b.1, 4, 4, STEEL);
                for k in [-5, 5] {
                    g.dot(b.0 + k, b.1, b'A');
                    g.dot(b.0, b.1 + k, b'A')
                }
            } else {
                for j in -5i32..=5 {
                    let h = if item == Hammer { 3 } else { 2 + (-j).max(0) };
                    stroke(
                        g,
                        end - h,
                        end + h,
                        j,
                        if j.abs() == 5 {
                            BLACK
                        } else if j < -2 {
                            b'K'
                        } else if j == 0 {
                            b'8'
                        } else {
                            b'r'
                        },
                    );
                }
                g.line(at(end + 2, -4), at(end + 2, 4), b'A');
            }
        }
        Bow => {
            g.line(at(-16, 0), at(16, 0), b'p');
            for j in -16..=16 {
                let (a, b) = at(j, 5 - j * j / 48);
                g.bar(a - 1, b, 2, b'8');
                g.dot(a, b, b'x')
            }
        }
        Stone | Bomb => {
            g.plate(x, y - 3, 4, 4, if item == Stone { STEEL } else { RED });
            if item == Bomb {
                g.stamp(x, y - 9, &["Lq", "8", "8"])
            }
        }
        Shield | Buckler => {
            let small = item == Buckler;
            let h = if small { 7 } else { 10 };
            let w = if side {
                4
            } else if small {
                6
            } else {
                7
            };
            let rim = if small { BRASS } else { STEEL };
            for j in -h..=h {
                let half = if small || !side {
                    ((1. - (j as f32 / (h as f32 + 0.4)).powi(2)).sqrt() * w as f32).round() as i32
                } else {
                    (w - ((-j - 1).max(0) * w / 11) - (j - 8).max(0)).max(1)
                };
                for i in -half..=half {
                    let (a, b) = at(j, i);
                    let color = if i.abs() == half || j.abs() == h {
                        BLACK
                    } else if i.abs() == half - 1 || j.abs() == h - 1 {
                        if j > h - 3 {
                            rim[3]
                        } else if i < 0 || j < -h + 3 {
                            rim[2]
                        } else {
                            rim[1]
                        }
                    } else if small {
                        if i < 0 { b'o' } else { b'g' }
                    } else if i == -4 && j > -5 && j < 6 {
                        b'o'
                    } else if i % 3 == 0 {
                        b'3'
                    } else if i < 0 {
                        b'm'
                    } else {
                        b'8'
                    };
                    g.dot(a, b, color);
                }
            }
            if !rear {
                g.plate(x, y, 3, 3, rim);
                g.dot(x - 1, y - 1, b'K');
                g.bar(x - 1, y - 2, 2, b'K');
                g.dot(x - 2, y - 1, b'A')
            }
        }
        _ => {}
    }
}

pub(in crate::editor::direction) fn render(
    lib: &Library,
    frame: usize,
    row: u8,
    kit: Costume,
) -> RgbaImage {
    let flip = row > 4;
    let p = Pose::new(HUMAN, frame, row.min(8 - row), 12);
    let mut g = Pen::new();
    let mut grips = lib.grips(HUMAN, frame, row);
    if flip {
        for h in &mut grips {
            h.pixel.0 = 31 - h.pixel.0;
            h.degrees = -h.degrees;
        }
    }
    if p.drop >= 46 {
        // The body rests on the floor. Keep the same gear through the last frame.
        g.limb((11, 58), (26, 60), 3, kit.hide());
        g.plate(13, 57, 8, 5, fabric(kit));
        g.plate(
            5,
            57,
            5,
            5,
            match kit.head {
                Some(Helm) => STEEL,
                Some(Hood) => BLUE,
                _ => identity::HAIR[kit.look.hair_color as usize],
            },
        );
        g.bar(2, 59, 5, kit.skin()[2]);
        for (h, item) in grips.into_iter().zip([kit.weapon, kit.off]) {
            if let Some(item) = item {
                attachment(&mut g, h, kit, item, true, true)
            }
        }
    } else {
        let metal = matches!(kit.body, Some(Plate | Mail));
        for side in [1, -1] {
            boot(&mut g, &p, kit, side);
        }
        for behind in [true, false] {
            for (i, grip) in grips.iter().enumerate() {
                let s = if i == 0 {
                    weapon_side(&p, flip)
                } else {
                    -weapon_side(&p, flip)
                };
                let arm_behind = p.rear || (p.row != 0 && s > 0);
                if arm_behind == behind {
                    let mut a = p.shoulder(s);
                    if !p.side {
                        a.0 += (3 - i32::from(kit.look.female)) * s
                    }
                    let h = grip.pixel;
                    let b = ((a.0 + h.0) / 2 + s * 2, (a.1 + h.1) / 2 + 3);
                    let r = fabric(kit);
                    let sleeve = match kit.cut() {
                        Garment::Apron => kit.skin(),
                        Garment::Vest => *b"7yEH",
                        Garment::Surcoat => STEEL,
                        _ => r,
                    };
                    g.limb(a, b, 3, sleeve);
                    g.limb(b, h, 3, if metal { STEEL } else { kit.skin() });
                    g.plate(a.0, a.1, 4, 4, sleeve);
                    if !metal && kit.body != Some(Tunic) && kit.cut() == Garment::Travel {
                        g.bar(a.0 - 2, a.1 + 2, 5, r[2]);
                        g.bar(a.0 - 2, a.1 + 3, 4, r[1]);
                        g.motif(
                            a.0 - 4,
                            a.1 - 4,
                            [kit.hide()[0], b'7', kit.hide()[2], kit.hide()[3]],
                            &[
                                "   33221",
                                "  4322221",
                                " 33222211",
                                "322221111",
                                "221111110",
                                "111111100",
                                "0000000",
                            ],
                        );
                        g.bar(b.0 - 2, b.1, 5, kit.hide()[0]);
                        g.bar(b.0 - 2, b.1 - 1, 4, kit.hide()[1]);
                    }
                    if metal {
                        g.bar(a.0 - 2, a.1 + 2, 5, r[0]);
                        g.dot(a.0 - 2, a.1 - 2, b'K')
                    }
                    let hand = if metal { STEEL } else { kit.skin() };
                    if !metal && kit.cut() != Garment::Apron {
                        g.motif(b.0 - 2, b.1 - 1, kit.hide(), &["32221", "22211", "11111"]);
                    }
                    g.motif(
                        h.0 - 3,
                        h.1 - 3,
                        hand,
                        &[
                            " 00000", "0233320", "0322220", "0232320", "0122210", " 01110", "  000",
                        ],
                    );
                }
                if grip.behind == behind
                    && let Some(item) = [kit.weapon, kit.off][i]
                {
                    attachment(&mut g, *grip, kit, item, p.side, p.rear);
                }
            }
            if behind {
                torso(&mut g, &p, kit);
                face(&mut g, &p, kit)
            }
        }
    }
    if flip {
        image::imageops::flip_horizontal_in_place(&mut g.0)
    }
    g.0
}
