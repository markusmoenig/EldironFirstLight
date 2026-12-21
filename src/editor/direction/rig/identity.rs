//! Two scales of pixel art, sharing dyes, headwear and features. A portrait
//! needs its own eyes, curls and collar at 32 px. It is never a cropped pose.
use super::*;
use crate::rpg_rules::encounter::Garment;
pub(crate) const SKINS: [Ramp; 7] = [
    *b"cyHK", *b"muEK", *b"8uEH", *b"8muE", *b"38mu", *b"38cm", *b"038c",
];
pub(crate) const HAIR: [Ramp; 7] = [
    *b"8oxH", *b"5goy", *b"38lu", *b"38cm", *b"037h", *b"37py", *b"7yHK",
];
pub(crate) const CLOTH: [Ramp; 7] = [
    *b"3cal", *b"16jC", *b"01ef", *b"352k", *b"5goy", *b"39hs", *b"39dn",
];
pub(crate) const HIDE: [Ramp; 7] = [
    *b"38cu", *b"38mx", *b"5goE", *b"35gB", *b"34pr", *b"036s", *b"39hd",
];
impl Costume {
    pub(super) fn cut(self) -> Garment {
        if self.body.is_none() {
            self.look.garment
        } else {
            Garment::Travel
        }
    }
    pub(super) fn hide(self) -> Ramp {
        HIDE[self.look.leather as usize]
    }
    pub(super) fn skin(self) -> Ramp {
        SKINS[self.look.skin as usize]
    }
    fn style(self) -> u8 {
        match self.head {
            Some(Gear::Helm) => 8,
            Some(Gear::Hood) => 7,
            _ => self.look.hair,
        }
    }
    fn locks(self) -> Ramp {
        match self.style() {
            7 => CLOTH[self.look.tunic as usize],
            8 => STEEL,
            9 => *b"7yHK",
            _ => HAIR[self.look.hair_color as usize],
        }
    }
}
// 1..4 are shade through glint. Non-numeric pixels use the native inks.
impl Pen {
    pub(super) fn motif(&mut self, x: i32, y: i32, r: Ramp, rows: &[&str]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, c) in row.bytes().enumerate() {
                if c != b' ' {
                    self.dot(
                        x + i as i32,
                        y + j as i32,
                        if (b'1'..=b'4').contains(&c) {
                            r[(c - b'1') as usize]
                        } else {
                            c
                        },
                    )
                }
            }
        }
    }
}
pub(in crate::editor::direction) fn portrait(k: Costume) -> RgbaImage {
    let mut g = Pen(RgbaImage::new(32, 32));
    let a = k.look;
    let h = k.locks();
    let s = k.skin();
    let hair = HAIR[a.hair_color as usize];
    let l = k.hide();
    let t = human::fabric(k);
    let style = k.style();
    let steel = matches!(k.body, Some(Gear::Plate | Gear::Mail)) || style == 8;
    let cut = k.cut();
    let pad = if steel {
        STEEL
    } else if cut == Garment::Habit {
        *b"7yHK"
    } else if matches!(cut, Garment::Ranger | Garment::Gown | Garment::Vest) {
        t
    } else {
        l
    };
    let width = if a.female { 1 } else { 0 };
    // Bust, neck, far pauldron, scarf and baldric.
    g.oval(16, 32, 16 - width, 12, BLACK);
    g.oval(16, 32, 15 - width, 11, t[1]);
    g.motif(
        21 - width,
        21,
        pad,
        &[
            "  1111",
            " 23433211",
            " 22333221",
            " 112233221",
            " 011222221",
            "  011111111",
            "   000000",
            "    122221",
            "     11221",
        ],
    );
    g.motif(
        10,
        17,
        s,
        &[
            "1222221",
            "12233321",
            "122233321",
            "1222233321",
            "01222233321",
            " 1122223321",
            " 0112222221",
            "   0111111",
        ],
    );
    g.motif(
        8,
        21,
        t,
        &[
            "320",
            "33320         02",
            "1233321000000123",
            " 012333333333321",
            "  01122222222110",
            "  3321111111122",
            "  2233222222223",
            "  1233333322223",
            "  1122233322213",
            "  1122222332112",
            "  0112233321112",
        ],
    );
    for j in 0..11 {
        g.bar(9 + j, 21 + j, 4, BLACK);
        g.bar(10 + j, 21 + j, 2, l[if j % 5 == 0 { 2 } else { 1 }]);
    }
    g.motif(14, 27, *b"58oE", &[" 34", "3233", " 321", "  1"]);
    g.motif(
        width,
        21,
        pad,
        &[
            "     111110",
            "   234333210",
            "  23443322210",
            " 233332222210",
            " 322222211110",
            "1222222111110",
            "1111111110000",
            "000111000221",
            "  00022221110",
            "  1222211100",
            "  11111000",
        ],
    );
    if cut == Garment::Apron {
        g.motif(
            5,
            23,
            s,
            &[
                "344331", "3333321", "2222211", "222211", "111110", " 1110", " 1110", " 0110",
                "  00",
            ],
        );
    }
    if matches!(style, 1 | 3 | 7 | 9) {
        g.oval(13, 14, 11, 11, h[0]);
    }
    // Jaw and brow. Face changes the chin, bridge, eyes and markings.
    let jaw = [-1, 0, 1, 0, 1, -1][a.face as usize] - width;
    g.oval(16, 11, 9, 9, BLACK);
    g.oval(16, 11, 8, 8, s[2]);
    g.motif(
        10,
        4,
        s,
        &[
            "  2233333444",
            " 2223333344442",
            " 22223333334432",
            "122223333333332",
            "112223333333332",
            "112222333333332",
            "112222222223322",
            "112222333322332",
            "112223333323332",
            "1122333443233431",
            "1122333332233331",
            "1122233322222221",
            " 11222233333332",
            "  1122222223322",
            "   11222333332",
            "    112233332",
            "     1122221",
            "      11111",
        ],
    );
    for j in 0..5 {
        g.bar(13 + j / 2 - jaw, 16 + j, 2, s[1]);
    }
    g.motif(
        8,
        12,
        s,
        &[" 2221", "23332", "23112", "22132", " 2221", "  11"],
    );
    let eye = 11 + i32::from(matches!(a.face, 1 | 4));
    let x = 15 - i32::from(matches!(a.face, 0 | 4));
    g.motif(
        x,
        eye - 2,
        hair,
        &["11111  11", "   111 11", " H00   H0", "  00    0"],
    );
    g.motif(20, eye, s, &[" 33", " 34", " 344", " 2332", " 111"]);
    g.bar(19, 17, 5, if a.female { b'a' } else { s[0] });
    g.bar(20, 18, 3, s[3]);
    // Dark eyebrows remain visible under pale hair.
    g.bar(x, eye - 2, 5, b'3');
    g.bar(x + 7, eye - 2, 2, b'3');
    g.bar(x + 1, eye, 2, b'0');
    g.dot(x, eye, b'H');
    g.dot(x + 1, eye + 1, b'0');
    g.dot(x + 8, eye, b'0');
    g.bar(20, eye + 2, 3, s[3]);
    match a.face {
        1 => g.stamp(15, 15, &["c c c", " c"]),
        3 => g.stamp(15, 8, &["u", " c", " c", "  c", "  u", "   c"]),
        4 => g.stamp(14, 13, &[" 8mm", "c", " mmm", "  m"]),
        5 => g.stamp(14, 13, &["aaa", " a"]),
        _ => {}
    }
    if a.female {
        g.stamp(8, 16, &["o x", "o x", " o "]);
    }
    if a.female && a.beard == 0 {
        g.bar(19, 17, 4, b'a');
        g.bar(20, 18, 3, b'c');
        g.bar(17, 15, 2, s[1]);
        g.bar(14, eye - 1, 5, BLACK);
        g.dot(14, eye, b'3');
    }
    match a.beard {
        1 | 4 => {
            g.motif(
                11,
                14,
                hair,
                &[
                    "21",
                    "221    122222",
                    "12221223332332",
                    " 1223311111111",
                    "  1222233332211",
                    "   112232232221",
                    "    11122112111",
                    "      1111111",
                ],
            );
            if a.beard == 4 {
                g.motif(
                    13,
                    18,
                    hair,
                    &[
                        "12233322333221",
                        "12223332333211",
                        " 122233323322",
                        "  12223323221",
                        "   112322221",
                        "     122221",
                        "      1221",
                        "       11",
                    ],
                )
            }
        }
        2 => g.motif(
            16,
            15,
            hair,
            &[
                " 12233321",
                "1221111221",
                "11      11",
                "   2322",
                "  12221",
                "  1111",
            ],
        ),
        3 => g.motif(
            15,
            15,
            hair,
            &["   1223321", " 1222212221", "12211   1121", "11        1"],
        ),
        _ => {}
    }
    match style {
        0 => g.motif(
            4,
            1,
            h,
            &[
                "        222333331",
                "      1234443333221",
                "    1222222333332221",
                "  1233332222233222211",
                " 12222222211122211221",
                " 11122333322221111111",
                "   123332221111",
                "  123322211",
                "22332211221",
                " 12221112221",
                "  11111 1221",
                "   111   121",
                "   112   11",
                "    12",
                "     1",
            ],
        ),
        1 => {
            for (x, y) in [
                (19, 4),
                (15, 3),
                (11, 4),
                (8, 6),
                (13, 7),
                (6, 9),
                (9, 10),
                (5, 13),
                (4, 17),
                (6, 19),
                (3, 21),
            ] {
                g.motif(
                    x - 3,
                    y - 2,
                    h,
                    &["  3322", " 432221", "3321111", "221112", "11121", " 11"],
                );
            }
        }
        2 => g.motif(
            6,
            2,
            h,
            &[
                "     2333333332",
                "   33344333333222",
                "  3222222332222221",
                " 32211112222211121",
                " 2211111111111111",
                "12222111",
                "112221",
                " 12221",
                "  1111",
            ],
        ),
        4 => g.motif(
            8,
            3,
            s,
            &[
                "     23334443",
                "   223344444332",
                "  22333333333332",
                " 122233333333332",
                "122223333",
                "11222",
                "1111",
            ],
        ),
        7 | 8 | 9 => {
            if style == 8 {
                g.motif(
                    4,
                    0,
                    h,
                    &[
                        "         3443",
                        "        34223",
                        "      1233233311",
                        "    12344322222321",
                        "   12333221222223221",
                        "  1233322112222222321",
                        "  2333221111111111121",
                        " 122111223334443333332",
                        " 111233333322222222222",
                        " 122322111111111111111",
                        " 122321001",
                        " 122331001",
                        " 122331001",
                        "  12331 01",
                        "  12231 01",
                        "  12221 01",
                        " 112221 01",
                        "1233221 01",
                        "2222111 01",
                        "1111111",
                    ],
                );
            } else {
                g.motif(
                    2,
                    0,
                    h,
                    &[
                        "          22223333",
                        "        222333333332",
                        "      122333333222221",
                        "     12333332221111221",
                        "    1233322221333333321",
                        "    2333222133        21",
                        "   122322233           21",
                        "   12222233            12",
                        "   1222233              1",
                        "   122233",
                        "  122333",
                        "  12233",
                        "  12233",
                        " 12233",
                        " 12233",
                        " 12233",
                        "12233",
                        "12233",
                        "122331",
                        "1222331",
                        " 11223331",
                        "  1112233321",
                        "     1122333321",
                        "        111222221",
                    ],
                );
                if style == 7 {
                    g.line((7, 16), (19, 4), b'o');
                    g.bar(19, 4, 5, b'x');
                }
            }
        }
        _ => {
            g.motif(
                5,
                1,
                h,
                &[
                    "        23333321",
                    "     1233334332221",
                    "   1233333222233221",
                    "  123332222111122221",
                    " 1233322211    11221",
                    " 12332221        121",
                    " 1223221          11",
                    "1223221",
                    "122221",
                    "12221",
                    " 1211",
                ],
            );
            if style == 5 {
                g.oval(5, 11, 4, 5, h[1]);
                g.bar(6, 7, 3, b'o');
            } else {
                for j in 0..15 {
                    g.bar(5 - j / 5, 10 + j, 4, h[0]);
                    g.bar(
                        6 - j / 5,
                        10 + j,
                        2,
                        h[if style == 6 && j % 3 == 0 { 2 } else { 1 }],
                    );
                }
            }
        }
    }
    if style == 7 || style == 9 {
        g.motif(
            11,
            4,
            hair,
            &[
                "       32211",
                "     32221",
                "    3221",
                "   3221",
                "  3221",
                " 3221",
                " 121",
                " 11",
                " 1",
            ],
        );
        g.bar(24, 10, 1, hair[0]);
    }
    if style == 1 {
        g.stamp(8, 16, &["x x", "x o", " E"]);
        g.bar(15, 12, 2, b'H');
        g.dot(17, 12, BLACK);
    }
    if cut == Garment::Vest {
        for j in 0..7 {
            g.bar(12 + j / 2, 25 + j, 2, l[1]);
            g.bar(22 - j / 2, 25 + j, 2, l[1]);
        }
        g.stamp(17, 28, &["E", "8", "E"]);
    }
    if cut == Garment::Habit {
        g.motif(
            11,
            26,
            *b"7yHK",
            &[
                "12222222222221",
                "123344334433321",
                "2334444444443331",
                "3344444444444332",
                "3344444444444332",
                "3344444444444332",
            ],
        );
        g.stamp(17, 28, &[" aa", "aaaa", " aa", " aa"]);
    }
    g.0
}

// The head sits on the moving collar. Keep individual eye pixels and the
// profile of the nose explicit, even when the diagonal is reflected.
pub(super) fn face(g: &mut Pen, p: &Pose, k: Costume) {
    let a = k.look;
    let style = k.style();
    let s = k.skin();
    let h = k.locks();
    let hair = HAIR[a.hair_color as usize];
    let x = 9 + p.turn() / 2;
    let y = 1 + p.bob();
    let d = p.turn() * 2;
    let jaw = if a.female || a.face == 0 { 3 } else { 4 };
    if matches!(style, 1 | 3 | 6 | 7 | 9) {
        g.oval(x + 5, y + 11, 6, 7, h[0]);
        for j in 0..10 {
            let u = x + (j / 4) - 1;
            g.bar(u, y + j + 7, 3, h[1]);
            g.dot(
                u,
                y + j + 7,
                if style == 6 && j % 3 == 2 { b'o' } else { h[2] },
            );
        }
    }
    g.oval(x + 6, y + 7, 6, 7, BLACK);
    g.oval(x + 6, y + 7, 5, 6, s[1]);
    let u = x + 6 + d;
    if !p.rear {
        g.oval(u, y + 10, jaw + 1, 4, BLACK);
        g.oval(u, y + 10, jaw, 3, s[2]);
        g.motif(
            u - 4,
            y + 4,
            s,
            &[
                "12233332", "12233333", "12222222", "12233333", "12334334", "12233333", " 122222",
                "  22332", "   111",
            ],
        );
        let b = y + 6 + i32::from(a.face == 1);
        g.bar(u - 3, b, 3, b'3');
        g.bar(u - 3, b + 1, 2, BLACK);
        g.dot(u - 3, b + 1, b'H');
        if !p.side {
            g.bar(u + 2, b, 2, b'3');
            g.dot(u + 2, b + 1, BLACK);
        }
        g.bar(u, b + 2, 2 + p.turn(), s[3]);
        g.bar(u, b + 3, 2 + p.turn(), s[1]);
        g.bar(u - 1, y + 11, 3, if a.female { b'a' } else { s[0] });
        g.bar(u - 3, y + 8, 3, s[2]);
        match a.face {
            0 => g.bar(u - 3, y + 6, 2, s[1]),
            3 => g.line((u - 3, y + 5), (u - 1, y + 9), b'c'),
            4 => g.bar(u - 3, y + 8, 2, s[0]),
            5 => g.bar(u - 3, y + 9, 2, b'a'),
            _ => (),
        }
        g.dot(u - 2, b + 1, BLACK);
        g.dot(u, b + 1, s[2]);
        g.dot(u + 1, b + 1, s[2]);
        g.dot(u + 1, b + 2, s[2]);
        g.bar(u - 1, y + 9, 2, s[1]);
        if a.face == 2 {
            g.dot(u - 3, y + 8, s[3]);
        }
        if a.female && a.beard == 0 {
            g.bar(u - 1, y + 11, 3, b'a');
            g.dot(u - 1, y + 12, s[1]);
        }
        match a.beard {
            1 | 4 => {
                g.motif(
                    u - 5,
                    y + 9,
                    hair,
                    &[
                        "21       ",
                        "1222233332",
                        "1223111111",
                        " 122233322",
                        "  11122111",
                        "    1111",
                    ],
                );
                if a.beard == 4 {
                    g.motif(
                        u - 4,
                        y + 12,
                        hair,
                        &[
                            "123323332",
                            "122332321",
                            " 1233221",
                            "  12221",
                            "   121",
                            "    1",
                        ],
                    );
                }
            }
            2 => g.motif(
                u - 3,
                y + 10,
                hair,
                &[" 233332", "21    1", "  232", "  121"],
            ),
            3 => g.motif(u - 4, y + 10, hair, &["  233332", "2321  123", "11      1"]),
            _ => (),
        }
    } else {
        g.oval(x + 6, y + 8, 5, 5, h[0]);
        g.motif(
            x + 1,
            y + 5,
            h,
            &[
                "2333322222",
                "2232322221",
                "1222222111",
                " 123322221",
                "  1222221",
                "  121111",
                "   11",
            ],
        );
    }
    if p.row != 4 && style < 7 {
        g.motif(u - 6, y + 8, s, &["222", "312", " 22"]);
        if a.female {
            g.dot(u - 5, y + 11, b'o')
        }
    }
    if style == 1 {
        g.motif(
            x - 2,
            y + 5,
            h,
            &[
                "  321", " 4321", " 3211", " 211", "321", "211", " 321", "321", "21", "1",
            ],
        );
        if !p.rear {
            g.dot(u - 3, y + 8, b'H');
            g.dot(u - 5, y + 11, b'x');
        }
    }
    if style == 4 {
        g.oval(x + 6, y + 5, 5, 4, s[2]);
        g.bar(x + 2, y + 4, 2, s[1]);
        g.bar(x + 1, y + 5, 2, s[1]);
        g.bar(x + 5, y + 2, 4, s[3]);
        if !p.rear {
            g.bar(u - 3, y + 6, 3, hair[0]);
            g.dot(u - 3, y + 7, b'H');
            g.bar(u + 1, y + 6, 2, hair[0]);
            g.bar(u, y + 8, 2, s[3]);
            g.bar(u - 2, y + 9, 2, s[1]);
            g.dot(u - 2, y + 7, BLACK);
            if !p.side {
                g.dot(u + 2, y + 7, BLACK)
            }
        }
    } else if style == 8 {
        g.motif(
            x,
            y,
            h,
            &[
                "     343",
                "   2332332",
                "  343222332",
                " 33221112221",
                "122111111111",
                "1233344433333",
                "1222111111111",
                "1221",
                "1221",
                "1231",
                "1231",
                "1221",
                "2221",
                "1111",
            ],
        );
        if p.rear {
            g.oval(x + 6, y + 9, 6, 4, h[1]);
            g.bar(x + 1, y + 12, 10, h[0]);
        }
    } else if style >= 7 {
        g.motif(
            x - 1,
            y,
            h,
            &[
                "     233332",
                "   233332222",
                "  23332211221",
                " 2332213333331",
                " 232133     121",
                "12233        11",
                "1223",
                "1223",
                "1223",
                "123",
                "123",
                "123",
                "1223",
                "12223",
                " 112233",
                "  11223332",
                "    11222221",
            ],
        );
        if p.rear {
            g.oval(x + 6, y + 9, 6, 6, h[1]);
            g.bar(x + 1, y + 12, 8, h[0]);
        } else if style == 7 {
            g.motif(x + 1, y + 5, hair, &["  32", " 321", "321", "21", "11"]);
            g.line((x + 2, y + 7), (x + 7, y + 3), b'o');
            g.bar(x + 7, y + 3, 5, b'x');
        }
    } else {
        match style {
            0 => g.motif(
                x - 1,
                y,
                h,
                &[
                    "     33332",
                    "   224433322",
                    "  12222333221",
                    "  233322222221",
                    " 1222122111111",
                    "2233211",
                    " 12221",
                    "  1111",
                ],
            ),
            1 => g.motif(
                x - 1,
                y,
                h,
                &[
                    "    332 232",
                    "  2332233222",
                    " 332223221221",
                    " 221221111111",
                    "332211 11",
                    "122322",
                    " 1221",
                    "  111",
                ],
            ),
            2 => g.motif(
                x,
                y + 1,
                h,
                &[
                    "   3333332",
                    "  332223322",
                    " 32222222221",
                    " 21111111111",
                    " 122",
                    " 11",
                ],
            ),
            _ => g.motif(
                x,
                y,
                h,
                &[
                    "    233332",
                    "  233332232",
                    " 23322211221",
                    " 322211  121",
                    "12221     11",
                    "1221",
                    "1221",
                    "1211",
                ],
            ),
        }
        if d > 0 && !p.rear {
            g.bar(x + 2, y + 6, d, hair[1]);
            g.bar(x + 2, y + 7, d, hair[0]);
        }
        if style == 5 {
            g.oval(x, y + 6, 3, 4, hair[1]);
            g.bar(x, y + 4, 3, b'o');
        }
        if p.rear && matches!(style, 1 | 3 | 6) {
            g.oval(x + 6, y + 11, 5, 7, h[1]);
            g.line((x + 3, y + 8), (x + 5, y + 15), h[2]);
        }
    }
}
