use super::*;
use ceiling::{Beams, Brush, Ceiling, Edit};

impl Panel<'_> {
    pub(super) fn ceiling_panel(
        &mut self,
        area: Rect,
        lib: &Library,
        settings: Ceiling,
        brush: &Brush,
        tool: Tool,
        map: bool,
    ) {
        let row = |y, h| rect(area.x, area.y + y, area.w, h);
        let half = |i: f32, y| {
            rect(
                area.x + i * (area.w + 5.) / 2.,
                area.y + y,
                (area.w - 5.) / 2.,
                36.,
            )
        };
        let action = |e| Action::Floor(FloorAction::Ceiling(e));
        let f = settings.finish;
        self.c.text(
            if map { "Map ceilings" } else { "Room brush" },
            row(0., 28.),
            19.,
            Face::Title,
            GOLD,
            false,
        );
        self.button(
            row(36., 36.),
            action(Edit::Open),
            if f.open {
                "Open ceiling"
            } else {
                "Closed ceiling"
            },
            f.open,
        );
        let slot = |ui: &mut Panel<'_>, y, beam: bool, id| {
            let r = row(y, 46.);
            let on = brush.beam == beam;
            ui.c.fill(r, INK);
            ui.glyph(lib, id, rect(r.x + 5., r.y + 4., 38., 38.));
            ui.c.text(
                &format!(
                    "{}   #{}",
                    if beam { "Beam tile" } else { "Ceiling tile" },
                    id
                ),
                rect(r.x + 51., r.y, r.w - 55., r.h),
                16.,
                Face::Body,
                if on { GOLD } else { TEXT },
                false,
            );
            ui.c.edge(r, if on { 2. } else { 1. }, if on { GOLD } else { EDGE });
            ui.hit(
                r,
                action(Edit::Slot(beam)),
                "Select a slot, then choose a tile on the left",
            );
        };
        let step = |ui: &mut Panel<'_>, y, label: &str, edit: fn(i32) -> Edit| {
            let r = row(y, 35.);
            ui.button(rect(r.x, r.y, 36., r.h), action(edit(-1)), "‹", false);
            ui.button(
                rect(r.right() - 36., r.y, 36., r.h),
                action(edit(1)),
                "›",
                false,
            );
            ui.c.label(label, rect(r.x + 37., r.y, r.w - 74., r.h), 16., TEXT);
        };
        if f.open {
            for (i, line) in [
                "An upper floor stays solid.",
                "Without one you see the sky.",
            ]
            .into_iter()
            .enumerate()
            {
                self.c
                    .label(line, row(94. + i as f32 * 26., 26.), 16., MUTED);
            }
        } else {
            slot(self, 80., false, f.tile);
            step(
                self,
                133.,
                &format!("Height   {:.2}", settings.height as f32 * 0.25),
                Edit::Height,
            );
            step(
                self,
                175.,
                match f.beams {
                    Beams::None => "No beams",
                    Beams::Parallel => "Parallel beams",
                    Beams::Crossed => "Crossed beams",
                },
                Edit::Pattern,
            );
            if f.beams != Beams::None {
                slot(self, 217., true, f.beam_tile);
                if f.beams == Beams::Parallel {
                    self.button(
                        row(270., 35.),
                        action(Edit::Direction),
                        if f.east_west {
                            "East – west"
                        } else {
                            "North – south"
                        },
                        false,
                    );
                }
                step(
                    self,
                    312.,
                    &format!("Spacing   {}", f.spacing),
                    Edit::Spacing,
                );
            }
            self.c.label(
                if settings.height < 10 && f.beams != Beams::None {
                    "Beams need height 2.50"
                } else {
                    "Choose artwork in Tiles"
                },
                row(350., 25.),
                15.,
                MUTED,
            );
        }
        if map {
            self.c
                .label("For rooms without overrides", row(384., 26.), 15., MUTED);
            self.button(
                row(420., 38.),
                action(Edit::Room),
                "Paint individual rooms…",
                false,
            );
        } else {
            for (i, b) in [Build::Ceiling, Build::InheritCeiling]
                .into_iter()
                .enumerate()
            {
                self.button(
                    half(i as f32, 380.),
                    Action::Floor(FloorAction::Paint(b)),
                    b.name(),
                    tool == Tool::Build(b),
                );
            }
            self.button(
                half(0., 424.),
                action(Edit::Sample),
                "Sample",
                brush.sampling,
            );
            self.button(
                half(1., 424.),
                action(Edit::Defaults),
                "Map defaults",
                false,
            );
            if area.h >= 494. {
                self.c.label(
                    if brush.sampling {
                        "Click a room to sample"
                    } else {
                        "Drag on plan · Gold = local"
                    },
                    row(466., 26.),
                    15.,
                    MUTED,
                );
            }
        }
    }
    pub(super) fn ceiling_overlay(&mut self, view: &View<'_>, plan: Plan) {
        let level = view.camera.level;
        for (&p, &cell) in view.map.layer(level) {
            if cell.wall.is_some() {
                continue;
            }
            let [x, z] = plan.xy(p[0] as f32, p[1] as f32);
            let size = plan.tile;
            let r = rect(x - size * 0.5, z - size * 0.5, size, size);
            let clip = r.intersect(plan.area);
            if clip.w <= 0. || clip.h <= 0. {
                continue;
            }
            let f = view.map.ceiling_at(cell).finish;
            if f.open {
                self.c.fill(r, [0.08, 0.36, 0.54, 0.75]);
            } else {
                self.c
                    .world_sprite(r, view.lib.uv(f.tile, 0), [1., 1., 1., 0.84]);
                let width = (size * 0.21).max(1.);
                if view.map.cap(level, p, cell) - view.map.low(level, p, cell) >= 2.5
                    && cell.surface.incline.is_none()
                {
                    for east in [false, true] {
                        if f.runs(p, east) {
                            let stripe = if east {
                                rect(r.x, z - width / 2., size, width)
                            } else {
                                rect(x - width / 2., r.y, width, size)
                            };
                            self.c.fill(stripe, INK);
                            self.c.world_sprite(
                                stripe.inset(0.5),
                                view.lib.uv(f.beam_tile, 0),
                                WHITE,
                            );
                        }
                    }
                }
            }
            let local = cell.ceiling.is_some() || cell.surface.height != Surface::default().height;
            self.c.edge(r, 1., if local { GOLD } else { EDGE });
        }
        let [x, y] = view.camera.point();
        let [cx, cy] = plan.xy(x as f32, y as f32);
        self.c.edge(
            rect(
                cx - plan.tile * 0.4,
                cy - plan.tile * 0.4,
                plan.tile * 0.8,
                plan.tile * 0.8,
            ),
            2.,
            rgb(0x70edbb),
        );
    }
}
