//! Native 32×64 pixel poses. Articulated parts are drawn back to front.
//! Each ink is an index in first-light.gpl (0–9, a–z, A–M).
use super::*;
pub(super) mod human;
pub(super) mod identity;
use image::Rgba;
type P = (i32, i32);
type Ink = u8;
type Ramp = [Ink; 4];
const STEEL: Ramp = *b"9rAK";

const LEATHER: Ramp = *b"38mo";
const SKIN: Ramp = *b"8mxE";
const BLACK: Ink = b'0';

pub(super) fn supports(id: BrushId) -> bool {
    matches!(id, 726..=760 | 763..=777 | 779..=815)
}
#[derive(Default)]
struct Pen(RgbaImage);
impl Pen {
    fn new() -> Self {
        Self(RgbaImage::new(32, 64))
    }
    fn dot(&mut self, x: i32, y: i32, c: Ink) {
        if let Some(out) = self.0.get_pixel_mut_checked(x as u32, y as u32) {
            if c == b' ' {
                *out = Rgba([0; 4]);
                return;
            }
            let index = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'z' => 10 + c - b'a',
                _ => 36 + c - b'A',
            };
            let [_, r, g, b] = colors::NATIVE[index as usize].to_be_bytes();
            *out = Rgba([r, g, b, 255])
        }
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, c: Ink) {
        for a in x..x + w {
            self.dot(a, y, c)
        }
    }
    fn stamp(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c != b' ' {
                    self.dot(x + i as i32, y + j as i32, c)
                }
            }
        }
    }
    fn line(&mut self, (x, y): P, (u, v): P, c: Ink) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.dot(x + (u - x) * i / n, y + (v - y) * i / n, c)
        }
    }
    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, c: Ink) {
        for j in -ry..=ry {
            let w =
                ((1. - (j as f32 / (ry as f32 + 0.25)).powi(2)).sqrt() * rx as f32).round() as i32;
            self.bar(x - w, y + j, 2 * w + 1, c)
        }
    }
    fn scale(&mut self, x: i32, y: i32, w: i32, r: Ramp) {
        self.bar(x - w, y, 2 * w + 1, BLACK);
        self.bar(x - w + 1, y, w * 2 - 1, r[0]);
        self.bar(x - w + 1, y, (w * 3 / 2).max(1), r[1]);
        self.bar(x - w + 1, y, (w / 2 - (y / 3) % 2).max(1), r[2]);
        if y % 7 == 0 {
            self.dot(x - w + 2, y, r[3])
        }
    }
    fn plate(&mut self, x: i32, y: i32, w: i32, h: i32, r: Ramp) {
        self.oval(x, y, w, h, BLACK);
        if w > 1 && h > 1 {
            self.oval(x, y, w - 1, h - 1, r[0]);
            self.oval(x - 1, y - 1, (w - 2).max(0), (h - 2).max(0), r[1]);
            self.bar(x - w + 2, y - h + 2, w - 1, r[2]);
            self.dot(x - w + 2, y - h + 2, r[3]);
            if w >= 3 {
                self.bar(x - w + 2, y - h + 1, w - 1, r[2]);
                self.bar(x - w + 1, y - 1, w / 2, r[2]);
                self.dot(x - w + 1, y - 2, r[2]);
                self.dot(x + w - 2, y + h - 2, r[0]);
                self.dot(x - w + 1, y, r[1]);
            }
        }
    }
    fn limb(&mut self, (x, y): P, (u, v): P, w: i32, r: Ramp) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for (dx, dy, size, ink) in [
            (0, 0, w, BLACK),
            (0, 0, w - 1, r[0]),
            (-1, 0, (w - 2).max(0), r[1]),
            (-1, -1, 0, r[2]),
        ] {
            for i in 0..=n {
                let a = x + (u - x) * i / n;
                let b = y + (v - y) * i / n;
                if size == 0 && (i > n * 2 / 3 || i % 6 == 4) {
                    continue;
                }
                self.oval(a + dx, b + dy, size, size, ink)
            }
        }
    }
    fn bone(&mut self, a: P, b: P) {
        self.line((a.0 + 1, a.1), (b.0 + 1, b.1), b'7');
        self.line(a, b, b'y');
        self.line((a.0 - 1, a.1), (b.0 - 1, b.1), b'p');
        for (x, y) in [a, b] {
            self.oval(x, y, 2, 1, b'7');
            self.bar(x - 1, y - 1, 2, b'H');
            self.bar(x - 1, y, 2, b'y');
            self.dot(x - 1, y, b'K')
        }
    }
}

// Hands are expressed in the same local pixel space as a character sheet.
// The weapon hand and off hand retain their identities through a turn.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grip {
    pub pixel: P,
    pub behind: bool,
    pub degrees: i16,
}
struct Pose {
    id: BrushId,
    row: u8,
    f: usize,
    side: bool,
    rear: bool,
    walk: i32,
    swing: i32,
    lift: i32,
    drop: i32,
}
impl Pose {
    fn new(id: BrushId, f: usize, row: u8, n: usize) -> Self {
        let fall = if n == 16 {
            12
        } else if id == 737 {
            9
        } else {
            8
        };
        let drop = if n >= 12 && f >= fall {
            if f == n - 1 {
                46
            } else {
                (f - fall + 1) as i32 * 8
            }
        } else {
            0
        };
        let swing = match f {
            5 => 1,
            6 => 2,
            7 => 3,
            8 if id == 737 => 2,
            _ => 0,
        };
        Self {
            id,
            row,
            f,
            side: row == 2,
            rear: row >= 3,
            walk: match f {
                1 => 1,
                3 => -1,
                _ => 0,
            },
            swing,
            lift: if n == 16 && (8..12).contains(&f) {
                (f as i32 - 7) * 3
            } else {
                0
            },
            drop,
        }
    }
    fn turn(&self) -> i32 {
        if self.row == 4 || self.row == 0 {
            0
        } else if self.side {
            2
        } else {
            1
        }
    }
    fn spread(&self) -> i32 {
        if self.row == 4 {
            6
        } else if self.side {
            1
        } else {
            4
        }
    }
    fn bob(&self) -> i32 {
        self.drop
            + if self.f == 4 {
                2
            } else if self.f == 2 {
                1
            } else {
                0
            }
    }
    fn shoulder(&self, s: i32) -> P {
        (
            15 + s * (self.spread() + 1),
            if self.id == 737 { 14 } else { 20 } + self.bob(),
        )
    }
    fn grip(&self, s: i32, weapon: bool) -> Grip {
        let (x, y) = self.shoulder(s);
        let mut dx = if self.side {
            if weapon { 8 } else { 3 }
        } else if self.row == 4 {
            4 * s
        } else {
            4 * s + 2
        };
        let mut dy = if self.id == 737 { 21 } else { 12 };
        let mut degrees = 0;
        if self.lift > 0 {
            dx += 3;
            dy -= self.lift + 7
        } else if self.swing > 0 && (weapon || self.id == 737) {
            (dx, dy, degrees) = match self.swing {
                1 => (-1, -2, -28),
                2 => (10, 1, 54),
                _ => (8, 9, 80),
            };
        } else {
            dx -= s * self.walk * 3;
        }
        Grip {
            pixel: ((x + dx).clamp(2, 29), y + dy),
            behind: self.row == 4 || s > 0,
            degrees,
        }
    }
}

fn bone_body(g: &mut Pen, p: &Pose) {
    let y = p.bob();
    let spine = if p.rear { 13 } else { 16 };
    let w = if p.side { 4 } else { 6 };
    g.bone((15 + p.turn(), y + 8), (spine, y + 13));
    g.bone((spine, y + 31), (15, y + 33));
    for s in [-1, 1] {
        g.bone(
            (15 + s * 3, y + 30),
            (15 + s * if p.side { 1 } else { 4 }, 34 + p.drop.min(12)),
        );
    }
    for j in 10..=32 {
        g.bar(spine - 1, y + j, 3, b'7');
        if j % 2 == 0 {
            g.bar(spine - 1, y + j, 2, b'y');
            g.dot(spine - 1, y + j, b'H')
        }
    }
    for j in 0..4 {
        let a = 14 + y + j * 3;
        let r = w - j / 2;
        g.line((15 - r, a), (14 - r, a + 1), b'p');
        g.line((14 - r, a + 1), (17, a + 3), b'7');
        g.line((14 - r, a), (17, a + 2), b'y');
        g.line((17, a + 2), (16 + r, a), b'p');
        g.bar(15 - r, a, 3, b'H');
        g.dot(14 - r, a + 1, b'K');
        g.dot(15 + r, a + 1, b'y');
        g.dot(17, a + 2, b'E');
    }
    if p.rear {
        g.stamp(
            10,
            y + 13,
            &[" yyy7   yp7", "pHHyp  pH7", " 7yy7  yp", "  7p   p"],
        );
    }
    g.bone((15 - w, y + 13), (15 + w, y + 13));
    g.stamp(
        10,
        y + 27,
        &[
            " py7     p7",
            "pHyypy7pyHy",
            " 7yyHppHy7",
            "  p7ppy7p",
            "  py777yp",
            "   7HpH7",
        ],
    );
    let x = if p.row == 4 { 10 } else { 12 };
    if p.rear {
        g.stamp(
            x,
            y,
            &[
                "   0000",
                " 0HyHHE0",
                "0HKMMKEyp",
                "pHKKKEEyp7",
                "pHKEEyyyp7",
                "pyEEyyyp77",
                " 7yypyp77",
                "  pyypp7",
                "   7pp7",
                "   0770",
            ],
        );
    } else if p.side {
        g.stamp(
            x,
            y,
            &[
                "   0000",
                " 0HKKKEy",
                "0HMMKKEyp",
                "pHKKKEEyyp",
                "pyEEyy700y",
                "7yEyp7000y",
                " pyyp7ppyH7",
                "  pp77y7H7",
                "    07p7HH",
                "      7777",
            ],
        );
    } else {
        g.stamp(
            x,
            y,
            &[
                "   0000",
                " 0yHKKHy",
                "0pHMMKKEy",
                "7yHKKKEHyp",
                "7pyEKHyyHK",
                "7pyp000yp0",
                " 7ypp07yp0",
                "  7pyyp0Hy",
                "   77yHEH7",
                "    7ppHp7",
            ],
        );
    }
}

fn clothes(id: BrushId) -> Ramp {
    match id {
        726 | 731 | 740 | 745 | 746 | 748 | 756 | 790 | 803 | 806 | 807 => *b"38mu",
        767 | 774 => *b"1efC",
        727 | 728 | 733 | 744 | 755 | 782 | 789 => *b"16jC",
        729 | 750 | 751 | 753 | 783 | 785 | 786 => STEEL,
        730 => *b"9nDJ",
        732 | 735 => *b"39hs",
        734 | 741 | 754 | 784 => *b"1evG",
        736 | 743 | 757 => *b"5kBF",
        738 | 791 | 798 => *b"7zAK",
        739 => *b"16jC",
        742 | 752 => *b"39dn",
        747 => *b"9sAK",
        792 => *b"3acw",
        749 => *b"3acm",
        787 => *b"2eiv",
        788 => *b"9dsJ",
        _ => LEATHER,
    }
}
fn robe(id: BrushId) -> bool {
    matches!(id, 734 | 738 | 739 | 752 | 782 | 788..=792 | 798)
}
fn armored(id: BrushId) -> bool {
    matches!(
        id,
        729 | 743 | 747 | 750 | 751 | 753 | 783 | 785 | 786 | 767 | 774
    )
}
fn sword(id: BrushId) -> bool {
    matches!(
        id,
        729 | 732 | 733 | 735 | 743 | 753 | 755 | 783 | 785 | 786
    )
}
fn staff(id: BrushId) -> bool {
    matches!(id, 734 | 739 | 782)
}
fn shield(id: BrushId) -> bool {
    matches!(id, 729 | 743 | 753 | 785 | 786)
}
fn body(g: &mut Pen, p: &Pose, r: Ramp) {
    let id = p.id;
    let y = p.bob();
    let w = if p.side { 6 } else { 8 };
    let metal = armored(id);
    let tunic = match id {
        749 | 726 | 731 | 755 => *b"16jC",
        747 | 751 | 787 => *b"3abq",
        734 => *b"1evG",
        730 => *b"9nDJ",
        748 => *b"39dn",
        756 => *b"16jC",
        741 | 784 | 754 | 728 | 733 => *b"3abq",
        _ => r,
    };
    let hem = if robe(id) { 59 } else { 40 };
    for j in 16..=hem {
        let width = match j {
            16 => w - 2,
            17..=22 => w + 1,
            23..=28 => w,
            29..=32 => w - 1,
            _ => w + 1 + (j - 33) / 9,
        };
        let ink = if j >= 33 { tunic } else { r };
        g.scale(15, y + j, width, ink);
        if j > 32 && (j % 7 != 0) {
            g.bar(12, y + j, 2, ink[1]);
            g.dot(16 + (j - 33) / 9, y + j, ink[0])
        }
        if (17..=28).contains(&j) {
            if j % 4 < 2 {
                g.bar(13, y + j, 3, r[1]);
            }
            if metal && j % 5 == 3 {
                g.bar(15 - w + 1, y + j, w * 2 - 1, r[0]);
                g.bar(15 - w + 2, y + j, 3, r[2]);
            }
        }
    }
    if id == 749 || matches!(id, 726 | 731 | 732 | 735 | 757 | 803 | 806 | 807) {
        for j in 0..15 {
            let x = if p.rear {
                18 - j * 2 / 3
            } else {
                10 + j * 2 / 3
            };
            g.bar(x, y + 16 + j, 4, if id == 749 { b'b' } else { b'8' });
            g.dot(x, y + 16 + j, if id == 749 { b'L' } else { b'm' })
        }
    }
    for j in 0..4 {
        g.bar(
            15 - w,
            y + 29 + j,
            2 * w + 1,
            if j == 0 || j == 3 { BLACK } else { b'8' },
        );
    }
    g.bar(12, y + 30, 4, b'm');
    g.bar(13, y + 31, 2, b'3');
    if metal {
        g.bar(15 - w, y + 28, w * 2 + 1, BLACK);
        g.bar(16 - w, y + 27, w * 2 - 1, r[0]);
        for i in 0..3 {
            let a = 11 + i * 4;
            g.bar(a, y + 30, 2, b'0');
            g.dot(a, y + 30, b'x');
            g.dot(a, y + 31, b'8');
        }
        g.bar(15 - w, y + 39, 2 * w + 1, r[0]);
        g.bar(15 - w, y + 40, w * 2 + 1, BLACK);
        if id == 783 {
            g.stamp(
                13,
                y + 33,
                &[
                    "0m880", "0m880", "0m850", "08m50", "08m50", "08850", "08850", " 850", "  0",
                ],
            )
        }
        if matches!(id, 747 | 751) {
            for j in 0..9 {
                let cx = 15 + p.turn() * 2;
                let width = if id == 747 && j < 4 { 4 - j / 2 } else { 1 };
                g.bar(cx - width, y + 17 + j, 2 * width + 1, b'b');
                g.dot(cx - width, y + 17 + j, b'q');
            }
        }
    }
    if p.rear && metal {
        g.stamp(
            10,
            y + 18,
            &[
                "rrAAAAAAr9",
                "A9rrrrrr99",
                "9 9999999",
                "  r99999",
                "   r999",
                "    99",
            ],
        )
    }
    if id == 747 && p.rear {
        for j in 0..22 {
            g.bar(13 - j / 6, y + 19 + j, 4 + j / 3, b'a');
            g.bar(14 - j / 6, y + 19 + j, 2, b'b')
        }
    }
    if matches!(id, 727 | 730 | 744 | 789 | 787 | 782 | 739) {
        for j in 0..13 {
            g.bar(10 + j * 3 / 4, y + 16 + j, 2, b'8');
            g.dot(10 + j * 3 / 4, y + 16 + j, b'x')
        }
    }
    if id == 752 {
        for j in 0..19 {
            g.bar(2 + j / 2, y + 41 + j, 27 - j, b' ');
        }
    }
    if robe(id) && id != 752 {
        for j in 0..25 {
            let a = 13 - j / 8;
            let c = if matches!(id, 739 | 792 | 791 | 790) {
                b'x'
            } else {
                r[2]
            };
            g.bar(a, y + 33 + j, 2, r[0]);
            g.dot(a, y + 33 + j, c);
            g.bar(17 + j / 8, y + 33 + j, 2, r[0]);
            if !p.rear {
                g.bar(17 + j / 8, y + 33 + j, 2, c)
            }
            if j > 10 {
                g.bar(8 - j / 10, y + 33 + j, 2, r[1]);
            }
        }
        g.bar(6, y + 58, 19, r[2]);
        g.bar(7, y + 57, 17, r[0])
    }
}

fn head(g: &mut Pen, p: &Pose, r: Ramp) {
    let id = p.id;
    let x = 15 + p.turn();
    let y = p.bob();
    let hat = matches!(id, 728 | 733 | 745 | 755);
    let hood = matches!(id, 727 | 730 | 738 | 744 | 752 | 782 | 789 | 798);
    let beast = matches!(id, 803 | 806 | 807);
    let cap = if id == 731 {
        *b"3abq"
    } else if id == 736 {
        *b"8xBF"
    } else if id == 745 {
        LEATHER
    } else if armored(id) || hat || hood || matches!(id, 739 | 754 | 784 | 790..=792) || beast {
        r
    } else {
        LEATHER
    };
    let flesh = if matches!(id, 754 | 767 | 774) {
        r
    } else {
        SKIN
    };
    if !p.rear {
        g.plate(x + 1, y + 11, 5, 6, flesh);
        g.stamp(
            x + 2,
            y + 10,
            &["xx80", "x0x0", "uxxx0", "umm80", "m308", "88m"],
        );
    }
    let h = if p.rear { 7 } else { 6 };
    g.plate(x - 1, y + 9, 6, h, cap);
    if !p.rear {
        g.plate(x - 5, y + 13, 2, 4, cap);
        g.stamp(
            x,
            y + 10,
            &["00000", "x00x0", "xxuxx0", "mmmx80", "mm380", "8mm0"],
        );
        if !p.side {
            g.dot(x + 4, y + 11, BLACK)
        }
        if hood {
            g.oval(x + 2, y + 12, 3, 4, BLACK);
            g.dot(x + 3, y + 11, b'K')
        }
        if beast {
            g.plate(x + 4, y + 14, 4, 3, LEATHER);
            g.dot(x + 6, y + 13, BLACK)
        }
    }
    if p.rear {
        for j in 0..4 {
            let k = x - 4 + j * 2;
            g.bar(k, y + 12 + j % 2, 2, cap[0]);
            g.dot(k, y + 14 + j % 2, cap[1])
        }
    }
    if armored(id) {
        g.bar(x - 6, y + 9, 12, b'0');
        g.bar(x - 5, y + 8, 10, b'r');
        g.bar(x - 5, y + 8, 4, b'A');
        g.dot(x - 4, y + 8, b'K');
        if !p.rear {
            g.plate(x - 3, y + 13, 2, 4, cap);
            g.dot(x - 3, y + 11, b'K')
        } else {
            g.bar(x - 4, y + 14, 8, BLACK);
            g.bar(x - 3, y + 15, 6, b'r')
        }
    }
    if id == 734 || id == 788 || id == 730 || id == 727 || id == 744 {
        let hair = if id == 734 {
            *b"8xBF"
        } else if id == 727 || id == 744 {
            *b"347r"
        } else {
            LEATHER
        };
        let cx = if p.rear { x - 1 } else { x - 4 };
        g.plate(cx, y + 9, if p.rear { 6 } else { 3 }, 6, hair);
        for i in 0..3 {
            let dx = cx - 3 + 2 * i;
            g.limb((dx, y + 11), (dx - 1, y + 19 + 2 * i), 2, hair);
        }
    }
    if matches!(id, 741 | 784) {
        for s in [-1, 1] {
            g.limb((x - 1, y + 6), (x + s * 6, y + 3), 2, r);
            g.limb((x + s * 6, y + 3), (x + s * 10, y + 9), 2, r);
            g.plate(
                x + s * 10,
                y + 10,
                2,
                2,
                if s < 0 { *b"3abq" } else { *b"8mwL" },
            );
        }
    }
    if matches!(id, 754 | 767 | 774) && !p.rear {
        g.plate(x + 3, y + 13, 4, 4, r);
        g.dot(x + 4, y + 11, if id == 767 { b'L' } else { b'b' });
        g.bar(x + 3, y + 14, 4, BLACK);
        g.dot(x + 6, y + 14, b'H');
    }
    if matches!(id, 741 | 784 | 754 | 774) {
        let hat = if id == 754 { *b"3abq" } else { r };
        g.plate(x - 1, y + 6, 6, 4, hat);
        for s in [-1, 1] {
            g.line((x + 3 * s, y + 12), (x + 9 * s, y + 9), r[2]);
            g.line((x + 4 * s, y + 13), (x + 8 * s, y + 10), r[1]);
        }
    }
    if matches!(id, 739 | 782 | 790..=792) && !p.rear {
        for j in 0..9 {
            let w = 4 - j / 3;
            g.scale(
                x + 4,
                y + 15 + j,
                w,
                if matches!(id, 782 | 791) {
                    STEEL
                } else {
                    LEATHER
                },
            );
        }
    }
    if id == 749 {
        for i in -5..=5 {
            g.bar(x + i, y + 10 - i / 3, 1, b'K');
            g.bar(x + i, y + 9 - i / 3, 1, b'A');
        }
    }
    if hat {
        g.bar(x - 9, y + 9, 19, BLACK);
        g.bar(x - 8, y + 8, 17, r[2]);
        if !p.rear {
            g.bar(x, y + 10, 5, BLACK);
            g.dot(x + 3, y + 10, b'H')
        }
        if matches!(id, 728 | 733 | 755) {
            g.stamp(x - 4, y, &[" 00", " 0Cj00", " 0jj61", " 1j661"])
        }
    }
    if matches!(id, 747 | 750 | 751 | 774 | 803 | 806 | 807) {
        for s in [-1, 1] {
            let a = x + s * 5;
            if id == 747 {
                g.limb((a, y + 8), (x + s * 10, y + 4), 2, *b"3abq");
                g.line((x + s * 10, y + 4), (x + s * 9, y), b'b');
                continue;
            }
            g.line((a, y + 9), (x + s * 9, y + 3), b'H');
            g.line((a, y + 10), (x + s * 9, y + 4), b'p');
            g.line((x + s * 9, y + 3), (x + s * 9, y + 1), b'K')
        }
    }
    if id == 739 {
        g.stamp(
            x - 5,
            y + 1,
            &["L   LL   L", "LL LLLL LL", "LLLLLLLLLL", "mmmmmmmmmm"],
        )
    }
}
fn legs(g: &mut Pen, p: &Pose, s: i32) {
    let w = if p.side { 2 } else { 4 };
    let stride = p.walk * s * (if p.side { 7 } else { 4 });
    let hip = (15 + w * s, 34 + p.drop.min(12));
    let knee = (
        15 + w * s + stride / 2 + p.drop.min(10) + if p.side { 2 } else { 0 },
        45 + p.drop / 3,
    );
    let foot = (
        15 + (w + if p.side { 1 } else { 3 }) * s + stride,
        58 - if stride < 0 { 2 } else { 0 },
    );
    if p.id == 737 {
        g.bone(hip, knee);
        g.dot(knee.0 - 1, knee.1, b'K');
        g.line((knee.0 + 2, knee.1 + 1), (foot.0 + 1, foot.1 - 2), b'7');
        g.bone(knee, foot);
        g.bone(foot, (foot.0 + p.turn(), 61));
        g.bar(foot.0 - 2, 62, 5 + p.turn(), b'y');
        g.dot(foot.0 + 2, 61, b'H');
    } else {
        let leg = match p.id {
            727 | 730 | 744 | 742 | 755 | 756 | 787 | 789 => *b"3abq",
            741 | 754 | 774 | 784 => *b"1evG",
            736 | 746 | 803 | 806 | 807 => LEATHER,
            id if armored(id) => STEEL,
            _ => *b"16jC",
        };
        let boot = if armored(p.id) { STEEL } else { LEATHER };
        g.limb(hip, knee, 3, leg);
        g.limb(knee, foot, 3, boot);
        g.plate(knee.0, knee.1, 3, 3, boot);
        if armored(p.id) {
            g.bar(knee.0 - 2, knee.1 - 4, 5, b'a');
            g.bar(knee.0 - 2, knee.1 - 3, 5, b'3');
            g.bar(foot.0 - 2, foot.1 - 1, 5, BLACK);
            g.bar(foot.0 - 1, foot.1 - 2, 2, b'9');
            g.bar(knee.0 - 1, knee.1, 2, b'A');
        }
        g.plate(foot.0 + p.turn(), foot.1 + 1, 4, 3, boot);
        g.bar(foot.0 + p.turn() - 3, foot.1 + 4, 7, BLACK)
    }
}
fn arm(g: &mut Pen, p: &Pose, s: i32, r: Ramp, weapon: bool) {
    let id = p.id;
    let a = p.shoulder(s);
    let grip = p.grip(s, weapon);
    let h = grip.pixel;
    let b = (
        (a.0 + h.0) / 2 + if p.side { -2 } else { s * 2 },
        (a.1 + h.1) / 2 + 2,
    );
    if id == 737 {
        g.bone(a, b);
        g.bone(b, h);
        g.line((b.0 + 2, b.1 + 1), (h.0 + 1, h.1 - 2), b'7');
        g.stamp(h.0 - 1, h.1, &["yy7", "pEH7", "h h"]);
        return;
    }
    let gauntlet = if armored(id) || robe(id) { r } else { SKIN };
    g.limb(a, b, 3, r);
    g.limb(b, h, 2, gauntlet);
    g.plate(a.0, a.1, 4, 4, r);
    g.plate(h.0, h.1, 3, 3, gauntlet);
    g.bar(a.0 - 2, a.1 + 3, 5, r[0]);
    g.bar(a.0 - 3, a.1 + 2, 3, r[1]);
    g.bar(b.0 - 1, b.1, 3, BLACK);
    if armored(id) {
        g.bar(a.0 - 2, a.1 - 1, 3, r[2]);
        g.dot(a.0 - 2, a.1 - 2, r[3]);
    }
    if weapon && sword(id) {
        let (x, y) = h;
        let t = (grip.degrees as f32).to_radians();
        let point = |l: f32, w: f32| {
            (
                (x as f32 + t.sin() * l + t.cos() * w).round() as i32,
                (y as f32 - t.cos() * l + t.sin() * w).round() as i32,
            )
        };
        for (j, c) in [BLACK, b'M', b'r', BLACK].into_iter().enumerate() {
            g.line(point(4., j as f32 - 1.), point(25., j as f32 - 1.), c)
        }
        g.line(point(3., -4.), point(3., 4.), BLACK);
        g.line(point(4., -3.), point(4., 3.), b'x');
        g.line(point(-3., 0.), point(-6., 0.), b'm');
    } else if weapon && matches!(id, 727 | 730 | 744 | 789) {
        for j in -16i32..=16 {
            let x = h.0 + (5 - j * j / 45).min(30 - h.0);
            let y = h.1 + j;
            g.bar(x - 1, y, 3, BLACK);
            g.dot(x, y, b'8');
            if j < 0 {
                g.dot(x - 1, y, b'm')
            }
            g.dot(h.0 - 2, y, b'5')
        }
    } else if weapon && staff(id) {
        let top = (h.1 - 32).max(5);
        for j in 0..3 {
            g.line(
                (h.0 + j, top),
                (h.0 + j, 59),
                [BLACK, b'm', b'8'][j as usize],
            );
        }
        g.plate(h.0 + 1, top, 3, 4, *b"8mwL");
        g.dot(h.0 + 1, top - 2, b'M');
    } else if !weapon && matches!(id, 803 | 806) {
        g.line((h.0, h.1 - 4), (h.0 - 1, h.1 + 21), b'm');
        g.plate(h.0, h.1 + 16, 4, 5, STEEL);
    } else if weapon && matches!(id, 740 | 745) {
        g.plate(h.0 - 2, h.1 - 4, 5, 7, LEATHER);
        g.limb((h.0, h.1 - 5), (h.0 + 5, h.1 - 14), 2, LEATHER);
        g.oval(h.0 - 2, h.1 - 4, 2, 2, BLACK);
    } else if !weapon && shield(id) {
        let color = match id {
            743 => *b"25kB",
            785 | 786 => STEEL,
            _ => *b"16jC",
        };
        let x = h.0;
        let y = h.1 - 6;
        for j in 0..19 {
            let w = if p.row == 4 {
                2
            } else {
                6 - (j - 11).max(0) / 2
            };
            g.scale(x, y + j, w, STEEL);
            if j > 1 && j < 17 {
                g.bar(x - w + 2, y + j, 2 * w - 3, color[1])
            }
        }
        g.bar(x - 1, y + 4, 3, b'C');
        g.line((x, y + 5), (x, y + 13), b'j')
    } else if !weapon && id == 749 {
        g.plate(h.0, h.1 + 3, 3, 4, LEATHER);
        g.plate(h.0, h.1 - 4, 4, 3, STEEL)
    }
}
fn weapon_side(p: &Pose, left: bool) -> i32 {
    (if left { -1 } else { 1 }) * (if p.rear { -1 } else { 1 }) * (if p.id == 739 { -1 } else { 1 })
}

fn inset(id: BrushId) -> i32 {
    match id {
        742 | 746 | 757 => 23,
        740 | 741 | 745 | 752 | 754 | 767 | 774 | 784 => 12,
        758 | 764 | 797 => 18,
        _ => 0,
    }
}
// Default guide points in logical 32 × 64 coordinates. Fronts are original
// hand-drawn sprites. Other rows use the same joints as the pose renderer.
pub(super) fn anchors(id: BrushId, n: usize, f: usize, view: u8) -> [Grip; 2] {
    let p = Pose::new(id, f, view.min(8 - view), n);
    let left = view > 4;
    let s = weapon_side(&p, left);
    [s, -s].map(|hand| {
        let mut grip = p.grip(hand, hand == s);
        let (mut x, mut y) = grip.pixel;
        if view == 0 {
            grip.behind = false;
            x = 15 + hand * if id == 737 { 10 } else { 11 };
            y = if id == 737 { 35 } else { 31 };
            if p.swing != 0 && (hand == s || id == 737) {
                y -= 14
            }
            y -= p.lift;
        }
        // Keep the arc of a long weapon inside the 32-pixel cell. A frontal
        // swing travels across the chest, a side swing extends toward the foe.
        if id == HUMAN && matches!(p.row, 1 | 3) && p.swing == 0 {
            x = (15 + hand * 12 + if p.row == 1 { 1 } else { 0 }) - p.walk * hand * 3;
        }
        if id == HUMAN && hand == s && p.swing > 0 {
            (x, y, grip.degrees) = match (p.row, p.swing) {
                (0, 1) => (24, 24, -12),
                (0, 2) => (19, 24, -35),
                (0, _) => (21, 32, -46),
                (4, 1) => (7, 24, 12),
                (4, 2) => (10, 24, 35),
                (4, _) => (9, 32, 46),
                (_, 1) => (16 + hand * 4, 22, -22),
                (_, 2) => (17 + hand * 2, 25, 25),
                _ => (18 + hand * 2, 32, 39),
            };
        }
        if id == HUMAN && p.drop > 0 && view == 0 {
            y += p.drop;
        }
        if p.drop >= 46 {
            (x, y) = (15 + hand * 6, 59);
            grip.degrees = 90;
        } else if inset(id) > 0 {
            x = 3 + x * 26 / 32;
            y = inset(id) + y * (64 - inset(id)) / 64;
        }
        if left {
            x = 31 - x;
            grip.degrees = -grip.degrees
        }
        grip.pixel = (x.clamp(0, 31), y.clamp(0, 63));
        grip
    })
}
fn humanoid(p: &Pose, left: bool) -> RgbaImage {
    let mut g = Pen::new();
    let r = clothes(p.id);
    let armed = weapon_side(p, left);
    if !matches!(p.id, 752 | 798) {
        for s in [1, -1] {
            legs(&mut g, p, s)
        }
    }
    for back in [true, false] {
        for s in [1, -1] {
            if p.grip(s, s == armed).behind == back {
                arm(&mut g, p, s, r, s == armed)
            }
        }
        if back {
            if p.id == 737 {
                bone_body(&mut g, p)
            } else {
                body(&mut g, p, r);
                head(&mut g, p, r)
            }
        }
    }
    g.0
}
pub(super) fn render(lib: &Library, id: BrushId, f: usize, view: u8) -> RgbaImage {
    let left = view > 4;
    let n = lib.brush(id).frames.len();
    let p = Pose::new(id, f, view.min(8 - view), n);
    let mut img = if p.drop >= 46 {
        let r = lib.uv(id, f);
        image::imageops::crop_imm(&lib.pixels, r.x as u32, r.y as u32, 32, 64).to_image()
    } else if let Some(img) = creature(&p) {
        img
    } else {
        humanoid(&p, left)
    };
    // Shorter figures have their own baseline and shoulder height.
    let inset = inset(id) as u32;
    if inset > 0 && p.drop < 46 {
        let mut out = RgbaImage::new(32, 64);
        let part =
            image::imageops::resize(&img, 26, 64 - inset, image::imageops::FilterType::Nearest);
        image::imageops::replace(&mut out, &part, 3, inset.into());
        img = out
    }
    if left {
        image::imageops::flip_horizontal_in_place(&mut img)
    }
    img
}

// Nonhumanoids keep the body height and ground line of their source strip.
// A flying pose beats its wings, while a ground pose keeps its feet planted.
fn creature(p: &Pose) -> Option<RgbaImage> {
    let id = p.id;
    let t = p.turn();
    let back = p.rear;
    let beat = [0, -1, 0, 1][p.f % 4];
    let mut g = Pen::new();
    let r = match id {
        765 => *b"5kkB",
        766 | 770 => LEATHER,
        768 | 805 => STEEL,
        772 => *b"6jjC",
        793 => *b"abqq",
        799 => *b"eiiG",
        804 => *b"3acq",
        758 | 780 | 781 => *b"16jC",
        759 => *b"9dnJ",
        763 | 773 | 809 | 811 | 812 => STEEL,
        764 | 777 => *b"3acl",
        771 | 775 | 776 | 800 | 802 => *b"1evG",
        794 => *b"1evC",
        760 => *b"1eiv",
        769 | 796 | 797 | 808 => *b"3abq",
        779 | 795 | 801 | 810 | 815 => LEATHER,
        813 => *b"2eiG",
        814 => *b"9nDJ",
        _ => return None,
    };
    let eye = |g: &mut Pen, x: i32, y: i32| {
        if !back {
            g.bar(x - 1, y - 1, 3, BLACK);
            g.bar(x - 1, y, 3, BLACK);
            g.dot(x, y - 1, b'M')
        }
    };
    match id {
        765 => {
            // Rotate the roots around the mound while the tips wave independently.
            g.oval(15, 60, 14 - t, 3, r[0]);
            for j in 0..5 {
                let angle = (j * 8 + p.row as i32 * 5) as f32 * std::f32::consts::TAU / 40.;
                let x = 15 + (angle.cos() * 10.) as i32;
                let y = 58 + (angle.sin() * 3.) as i32;
                for i in 0..(15 + j * 2) {
                    let wave = ((p.f as f32 * 0.63 + i as f32 * 0.21 + angle).sin() * i as f32 / 5.)
                        as i32;
                    g.scale(x + wave, y - i, (4 - i / 6).max(1), r)
                }
            }
        }
        766 => {
            // The lid hinges on the back edge. The teeth follow its lower rim.
            let gap = [0, 3, 8, 3][p.f];
            let w = 13 - 2 * t;
            let edge = if back { 15 + w - 6 * t } else { 15 - w + 6 * t };
            for i in -w..=w {
                let x = 15 + i;
                let side = if back { x > edge } else { x < edge };
                let lift = if side {
                    gap * (x - edge).abs() / (6 * t).max(1)
                } else if back {
                    0
                } else {
                    gap
                };
                let wood = if side || (i + w) % 6 == 0 { b'8' } else { b'm' };
                g.line((x, 40 - lift), (x, 62), BLACK);
                if i.abs() == w {
                    continue;
                }
                g.line((x, 41 - lift), (x, 46 - lift), wood);
                g.line((x, 49), (x, 60), wood);
                if !back && !side && gap > 0 {
                    g.dot(x, 48 - lift, b'H');
                    if i % 3 == 0 {
                        g.dot(x, 49 - lift, b'K');
                        g.dot(x, 48, b'H')
                    }
                }
                if !side && i.abs() == w - 2 {
                    g.line((x, 41 - lift), (x, 60), b'3')
                }
            }
            if p.row == 1 {
                g.stamp(19, 46 - gap, &["00000", "0A970", "09730", "00000"])
            }
        }
        768 | 805 => {
            // Disembodied eyes narrow to dark slits when turned away.
            for s in [-1, 1] {
                if t == 2 && s == 1 {
                    continue;
                }
                let x = 15 + t * 4 + s * (8 - 2 * t);
                let y = 31 + beat;
                g.limb((x - s * 4, y + 1), (x + s * 3, y - 1), 2, [BLACK; 4]);
                if !back && p.f != 3 {
                    g.bar(x - 3, y, 6, if id == 805 { b'H' } else { b'A' });
                    g.dot(x + t, y, if id == 805 { b'L' } else { b'j' });
                    g.dot(x + t, y - 1, b'M');
                }
            }
        }
        770 => {
            let x = if back { 20 } else { 11 };
            let y = 42 + beat;
            for i in 0..19 {
                g.scale(x, y + i, 9 - i / 6, LEATHER);
                if i == 6 || i == 14 {
                    g.bar(x - 8, y + i, 16, b'p');
                    g.bar(x + 4, y + i, 4, b'7')
                }
            }
            g.plate(x, y, 9, 4, STEEL);
            g.oval(x + 1, y, 6, 2, b'a');
            if !back {
                g.bar(x + t - 4, y - 1, 6, b'b');
                g.dot(x + t - 3, y - 2, b'q')
            }
            let h = if back { 5 } else { 26 };
            g.stamp(
                h - 2,
                37 - beat,
                &[
                    "   0", "  0K0", " 0AK0", " 0KA0", " 0KA0", " 0KA0", " 0KA0", " 0KA0", " 0KA0",
                    " 0KA0", " 0KA0", " 0KA0", "000000", "ppp330", " 080", " 080", " 080", " 080",
                    " 080", " 000",
                ],
            );
        }
        772 | 793 | 799 => {
            let h = if p.f >= 8 {
                15 - 4 * (p.f as i32 - 8)
            } else {
                [17, 12, 22, 17][p.f % 4]
            };
            let w = if h > 19 {
                9
            } else if h < 15 {
                13
            } else {
                11
            };
            for i in 0..h {
                let radius =
                    (w as f32 * (1. - (i as f32 / h as f32).powi(2)).sqrt()).round() as i32;
                g.scale(15 + i * t / 12, 62 - i, radius.max(2), r);
            }
            if (5..8).contains(&p.f) {
                for s in [-1, 1] {
                    g.limb(
                        (15 + s * 6, 57),
                        (15 + s * (13 - 2 * t) + t, 44 + beat * 3),
                        2,
                        r,
                    )
                }
            }
            if !back && h >= 12 {
                let y = 62 - h * 3 / 5;
                for s in [-1, 1] {
                    if s == 1 && p.side {
                        continue;
                    }
                    let x = 15 + 4 * t + s * (4 - t);
                    g.oval(x, y, 1, 1, BLACK);
                    g.dot(x, y, if id == 793 { b'K' } else { b'L' })
                }
                if id == 793 {
                    g.bar(11 + 4 * t, y + 4, 8 - t, BLACK);
                    g.dot(13 + 4 * t, y + 4, b'K')
                }
            }
        }
        804 => {
            let y = 54 + beat;
            g.plate(15, y, 11 - t, 7, r);
            for s in [-1, 1] {
                g.plate(15 + s * (11 - 3 * t), y + 4, 4, 4, LEATHER);
                for j in -1..=1 {
                    g.dot(15 + s * (11 - 3 * t) + 2 * j, y + 6, b'y')
                }
            }
            if !back {
                let x = 15 + t * 4;
                g.plate(x, y + 3, 6 - t, 4, LEATHER);
                g.bar(x - 2, y + 2, 5, BLACK);
                g.bar(x - 1, y + 2, 2, b'q');
            }
        }
        758 | 763 | 764 | 797 => {
            let y = if id == 763 { 53 } else { 49 + beat };
            for s in [-1, 1] {
                for j in 0..4 {
                    let root = (15 + s * (4 - t) + j * 2, y + 2);
                    let knee = ((15 + s * (13 - t - j) + j * t).clamp(2, 29), y - 1 + j);
                    let foot = (
                        (knee.0 + s * (1 + beat * (1 - j % 2 * 2))).clamp(0, 31),
                        61 - j % 2,
                    );
                    g.limb(root, knee, 1, r);
                    g.limb(knee, foot, 1, r)
                }
            }
            g.plate(15 - t * 2, y, 8, 7, r);
            g.plate(15 + 4 * t, y + 4, 6, 5, r);
            if back {
                g.plate(15 - t * 2, y + 1, 9, 7, r)
            } else {
                for j in -1..=1 {
                    g.dot(16 + 4 * t + j * 2, y + 3, b'L')
                }
            }
        }
        759 | 776 | 779 | 780 | 796 => {
            let y = 35 + beat * 2;
            for s in [1, -1] {
                let size = 14 - 3 * t;
                for i in 1..=size {
                    let x = 15 + s * i - t;
                    let top = y - 7 + i / 3 + beat * i / 2;
                    let bottom = y + 3 - i / 4 - (i % 4 - 2).abs() + beat * i / 2;
                    g.line((x, top), (x, bottom), if i % 4 == 1 { r[0] } else { r[1] });
                    g.dot(x, top, r[3]);
                    g.dot(x, top + 1, r[2]);
                    g.dot(x, bottom, BLACK);
                }
            }
            g.plate(15, y, 5, 7, r);
            let x = 15 + 3 * t;
            if !back {
                g.plate(x, y - 2, 5, 4, r);
                for s in [-1, 1] {
                    g.line((x + s * 3, y - 3), (x + s * 5, y - 9), r[2]);
                    g.dot(x + s * 2, y - 2, b'b')
                }
            } else {
                g.line((12, y), (9 - t * 2, y + 6), r[0])
            }
        }
        769 | 773 | 802 => {
            let y = 33 + beat * 2;
            g.plate(
                15,
                y,
                if id == 773 { 6 } else { 11 },
                if id == 773 { 7 } else { 10 },
                if id == 773 { STEEL } else { r },
            );
            if !back {
                if id == 773 {
                    g.stamp(15, y, &["000AA00", "009r900", "rrr0rr", " 9Ar9", " rArA"])
                } else {
                    let x = 15 + t * 3;
                    g.plate(x, y, 7 - t * 2, 8, STEEL);
                    g.oval(x + 1, y, 3 - t, 5, r[1]);
                    g.line((x + 1, y - 3), (x + 1, y + 3), BLACK);
                    g.dot(x, y - 2, b'M')
                }
            }
        }
        771 | 775 | 777 | 781 | 794 => {
            g.plate(14, 58, 12, 4, r);
            for j in (0..19).rev() {
                let x = 15 + ((j as f32 / 4.).sin() * 5.) as i32 + beat;
                g.scale(x, 38 + j, 4, r);
                if j % 4 == 0 {
                    g.bar(x - 2, 38 + j, 3, r[3])
                }
            }
            let x = 15 + t * 2 + beat;
            if id == 775 {
                g.plate(x - 3, 42, 8, 9, r)
            }
            g.plate(x, 37, 6, 5, r);
            eye(&mut g, x + 3, 36);
            if !back {
                g.line((x + 4, 40), (x + 8, 41 + beat), b'b')
            }
        }
        760 => {
            for s in [-1, 1] {
                g.plate(15 + s * 6, 57, 5, 5, r);
                for i in 0..8 {
                    let x = 15 + s * (6 + i);
                    let h = 27 + i + beat * 3;
                    g.line((x, h), (x, 44 - i % 3), r[1]);
                    g.dot(x, h, r[3]);
                    g.dot(x, h + 1, r[2])
                }
            }
            g.plate(15, 45, 10, 13, r);
            g.plate(15 + 2 * t, 30, 8, 10, r);
            for s in [-1, 1] {
                g.limb((15 + 2 * t + s * 5, 24), (15 + 2 * t + s * 7, 17), 1, STEEL)
            }
            if !back {
                g.plate(15 + 2 * t, 43, 6, 10, *b"58mo");
                for y in 0..5 {
                    g.bar(11 + 2 * t, 37 + y * 3, 9, b'8')
                }
                g.plate(16 + 3 * t, 32, 7, 5, r);
                eye(&mut g, 16 + 3 * t, 27);
                g.dot(20 + 3 * t, 32, BLACK)
            } else {
                g.limb((13, 50), (5, 59), 3, r);
                for i in 0..7 {
                    g.plate(14 - t, 26 + 4 * i, 2, 2, *b"5goB")
                }
            }
        }
        801 => {
            for s in [-1, 1] {
                g.limb((15, 48), (15 + s * 9, 60), 2, r);
                g.limb((15, 40), (15 + s * 10, 31 + beat), 2, r)
            }
            g.limb((15, 55), (14, 28), 5, r);
            for s in [-1, 1, 0] {
                g.plate(15 + s * 8, 26 + s.abs() * 3 + beat, 8, 9, *b"2eiv")
            }
            if !back {
                eye(&mut g, 16 + t, 37)
            }
        }
        795 | 800 | 810..=812 | 814 | 815 => {
            let small = matches!(id, 800 | 812 | 795);
            let y = if small { 55 } else { 52 };
            let height = if small { 4 } else { 7 };
            let x = 15 + t * 4;
            let tail = 15 - t * 5;
            let len = if small { 3 } else { 7 };
            if id != 800 {
                g.limb((tail, y), (tail - 3, y - len), 1, r);
                if id == 810 || id == 815 {
                    g.limb((tail - 3, y - len), (tail - 1, y - len - 3), 1, r)
                }
            }
            for s in [-1, 1] {
                g.plate(15 + s * (4 + t), 60, 3, 2, r);
                g.plate(15 + s * (4 + t), 58, 2, 3, r);
            }
            g.plate(15 - t, y + 2, 7 + t * 2, height, r);
            if id != 795 {
                let ey = y - height + 2;
                for s in [-1, 1] {
                    if id == 811 {
                        g.limb((x + s * 2, ey), (x + s * 4, ey - 10), 2, r)
                    } else if id != 800 {
                        g.plate(x + s * 4, ey - 4, 2, 3, r)
                    }
                }
                g.plate(x, ey, 6, 5, r);
                if !back {
                    g.plate(x + t + 1, ey + 2, 3, 2, if id == 815 { SKIN } else { r });
                    eye(&mut g, x + 2, ey - 1);
                    g.dot(x + t + 2, ey + 1, BLACK);
                    if id == 800 {
                        g.plate(x + 2, ey - 4, 3, 3, r);
                        eye(&mut g, x + 3, ey - 4)
                    }
                } else {
                    g.plate(15 - t, y + 2, 7 + t, height, r)
                }
            }
        }
        808 | 809 | 813 => {
            let y = if id == 808 { 42 } else { 55 };
            for s in [-1, 1] {
                g.line((15 + s * 2, y + 4), (15 + s * 2, 61), b'm');
                g.bar(14 + s * 2, 61, 4, b'w')
            }
            g.plate(
                15,
                y,
                6 + t,
                if id == 808 { 9 } else { 5 },
                if id == 808 { *b"16jK" } else { r },
            );
            g.plate(13 - t, y, 4, 5, if id == 808 { *b"16jC" } else { r });
            let x = 15 + 3 * t;
            let h = y - if id == 808 { 10 } else { 5 };
            g.plate(x, h, 5, 5, r);
            if !back {
                g.bar(x + 3, h + 1, 5, b'w');
                eye(&mut g, x + 2, h)
            }
        }
        _ => unreachable!(),
    }
    Some(g.0)
}
