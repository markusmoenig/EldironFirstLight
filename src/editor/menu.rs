//! The logical commands are shared by the desktop menu bar and keyboard dispatch.
use super::*;

#[derive(Clone, Copy)]
pub struct Item {
    pub title: &'static str,
    pub key: char,
    pub shift: bool,
    pub separator_before: bool,
    action: Action,
}

const fn item(title: &'static str, key: char, action: Action) -> Item {
    Item {
        title,
        key,
        shift: false,
        separator_before: false,
        action,
    }
}
const fn shifted(title: &'static str, key: char, action: Action) -> Item {
    Item {
        shift: true,
        ..item(title, key, action)
    }
}

const fn section(title: &'static str, key: char, action: Action) -> Item {
    Item {
        separator_before: true,
        ..item(title, key, action)
    }
}

pub const GROUPS: &[(&str, &[Item])] = &[
    (
        "File",
        &[
            item("New Project…", 'n', Action::Launch(Some(Launch::Project))),
            shifted("New Blank Project", 'n', Action::Host(Command::Blank)),
            section("Open…", 'o', Action::Host(Command::Open)),
            section("Save", 's', Action::Host(Command::Save)),
            shifted("Save As…", 's', Action::Host(Command::SaveAs)),
            #[cfg(all(
                feature = "desktop",
                any(test, all(any(windows, target_os = "linux"), target_arch = "x86_64"))
            ))]
            section(
                "Check for Updates…",
                'u',
                Action::Update(UpdateAction::Check),
            ),
            #[cfg(all(feature = "desktop", any(test, not(target_vendor = "apple"))))]
            section("Quit", 'q', Action::Host(Command::Quit)),
        ],
    ),
    (
        "Edit",
        &[
            item("Undo", 'z', Action::Host(Command::Undo)),
            shifted("Redo", 'z', Action::Host(Command::Redo)),
            section("Copy Artwork", 'c', Action::Host(Command::Copy)),
            item("Paste", 'v', Action::Host(Command::Paste)),
            section("Find Brush…", 'f', Action::Search),
        ],
    ),
    (
        "View",
        &[
            item("Plan", '1', Action::Mode(Mode::Plan)),
            item("3D", '2', Action::Mode(Mode::Three)),
            item("Plan + 3D", '3', Action::Mode(Mode::Mixed)),
            section("Fit Plan", '0', Action::Fit),
        ],
    ),
    (
        "Tools",
        &[
            shifted("Place", 'b', Action::Tool(Tool::Paint)),
            shifted("Erase", 'e', Action::Tool(Tool::Erase)),
            shifted("Pick", 'i', Action::Tool(Tool::Pick)),
            shifted("Room", 'r', Action::Tool(Tool::Room)),
            shifted("Select", 'v', Action::Tool(Tool::Select)),
        ],
    ),
    (
        "Play",
        &[
            item(
                "Play in Editor",
                'p',
                Action::Start(PlayMode::Editor, Origin::Start),
            ),
            shifted(
                "Full Screen Play",
                'p',
                Action::Start(PlayMode::Full, Origin::Start),
            ),
            section(
                "Play Here in Editor",
                'k',
                Action::Start(PlayMode::Editor, Origin::Here),
            ),
            shifted(
                "Full Screen Here",
                'k',
                Action::Start(PlayMode::Full, Origin::Here),
            ),
            section("Stop Play", '.', Action::Play),
        ],
    ),
    (
        "Help",
        &[item("Creator’s Guide", '/', Action::Host(Command::Guide))],
    ),
];

impl Item {
    pub fn binding(key: char, shift: bool) -> Option<Self> {
        let (key, shift) = match (key.to_ascii_lowercase(), shift) {
            ('y', false) => ('z', true),
            pair => pair,
        };
        GROUPS
            .iter()
            .flat_map(|(_, items)| *items)
            .find(|it| it.key == key && it.shift == shift)
            .copied()
    }

    fn enabled(self, editor: &Editor) -> bool {
        if self.action == Action::Play {
            return (self.key == '.') == editor.playing.is_some();
        }
        if editor.playing.is_some() {
            return matches!(self.action, Action::Host(Command::Guide | Command::Quit));
        }
        match self.action {
            Action::Host(Command::Undo) => !editor.undo.is_empty() || editor.before.is_some(),
            Action::Host(Command::Redo) => !editor.redo.is_empty(),
            Action::Tool(Tool::Room) | Action::Fit => editor.mode != Mode::Three,
            _ => true,
        }
    }
}

impl Editor {
    pub fn shortcut(&mut self, key: char, shift: bool) -> Option<Command> {
        let item = Item::binding(key, shift)?;
        if self.creator.is_some() {
            if let Action::Host(cmd @ (Command::Undo | Command::Redo)) = item.action {
                self.history(cmd == Command::Redo);
            }
            return None;
        }
        if self.graph.is_some() {
            self.release();
            self.finish_name(true);
            if let Action::Host(Command::Copy | Command::Paste) = item.action {
                self.graph_command(if key.eq_ignore_ascii_case(&'c') {
                    graph::Command::CopyEvent
                } else {
                    graph::Command::PasteEvent
                });
            }
            if let Action::Host(cmd @ (Command::Undo | Command::Redo)) = item.action {
                self.history(cmd == Command::Redo);
            }
            return None;
        }
        #[cfg(feature = "desktop")]
        {
            if self.update_open() {
                return None;
            }
            self.menu = None;
        }
        self.clear_keys();
        self.launch = None;
        self.release();
        if !item.enabled(self) {
            return None;
        }
        self.finish_name(true);
        self.search = false;
        if item.action == Action::Search {
            self.show_tiles();
            if let Some(draft) = &mut self.draft {
                draft.lospec = None;
            }
            self.search = true;
            self.focus_field();
            self.scroll = 0.;
            return None;
        }
        self.activate(
            Hit {
                action: item.action,
                rect: Rect::default(),
                hint: String::new(),
            },
            false,
        )
    }
}

#[cfg(feature = "desktop")]
impl Editor {
    pub fn start_desktop(&mut self) {
        self.desktop_bar = cfg!(any(windows, target_os = "linux"));
        self.updates = updates::Updates::start();
    }

    pub fn poll_updates(&mut self) -> bool {
        self.updates.as_mut().is_some_and(updates::Updates::poll)
    }
    pub fn finish_update(&mut self, project: Option<&std::path::Path>) -> bool {
        self.updates.as_mut().is_some_and(|u| u.finish(project))
    }
    pub fn cancel_restart(&mut self) {
        if let Some(u) = &mut self.updates {
            u.cancel_restart();
        }
    }
    pub(super) fn update_open(&self) -> bool {
        self.updates.as_ref().is_some_and(|u| u.open)
    }
    pub(super) fn menu_overlay(&mut self) {
        if !self.desktop_bar {
            return;
        }
        let screen = self.canvas.screen;
        let bar = rect(0., 0., screen.w, 32.);
        self.canvas.fill(bar, INK);
        if self.menu.is_some() {
            self.hits.clear();
            self.menu_hit(screen, Action::Menu(None));
        }
        let mut x = 8.;
        let mut origin = 0.;
        for (i, (title, _)) in GROUPS.iter().enumerate() {
            let r = rect(x, 0., 68., 32.);
            let active = self.menu == Some(i);
            if active {
                origin = x;
                self.canvas.fill(r, rgb(0x313d47));
            }
            let color = if active || r.has(self.mouse) {
                GOLD
            } else {
                TEXT
            };
            self.canvas.label(title, r, 17., color);
            self.menu_hit(r, Action::Menu((!active).then_some(i)));
            x = r.right();
        }
        let mut dialog = None;
        if let Some(updates) = &self.updates {
            if updates.open {
                dialog = Some(updates.dialog());
            } else if updates.notify() {
                let badge = rect(bar.right() - 196., 1., 184., 30.);
                self.canvas.button(badge, true, badge.has(self.mouse));
                self.canvas.label("Update available", badge, 16., INK);
                self.menu_hit(badge, Action::Update(UpdateAction::Check));
            }
        }
        if let Some(i) = self.menu {
            let items = GROUPS[i].1;
            const ROW: f32 = 36.;
            const GAP: f32 = 7.;
            let separators = items.iter().filter(|item| item.separator_before).count();
            let height = items.len() as f32 * ROW + separators as f32 * GAP + 8.;
            let panel = rect(origin, bar.bottom(), 328., height);
            self.canvas.fill(panel, rgb(0x172129));
            self.canvas.edge(panel, 1., EDGE);
            let mut y = panel.y + 4.;
            for item in items {
                if item.separator_before {
                    self.canvas
                        .fill(rect(panel.x + 9., y + 3., panel.w - 18., 1.), EDGE);
                    y += GAP;
                }
                let row = rect(panel.x + 4., y, panel.w - 8., ROW);
                y = row.bottom();
                let enabled = item.enabled(self);
                if enabled && row.has(self.mouse) {
                    self.canvas.fill(row, rgb(0x34434f));
                }
                self.canvas.text(
                    item.title,
                    rect(row.x + 10., row.y, 196., row.h),
                    17.,
                    Face::Body,
                    if enabled { TEXT } else { MUTED },
                    false,
                );
                let key = format!(
                    "Ctrl+{}{}",
                    if item.shift { "Shift+" } else { "" },
                    item.key.to_ascii_uppercase()
                );
                self.canvas.text(
                    &key,
                    rect(row.right() - 112., row.y, 110., row.h),
                    15.,
                    Face::Body,
                    MUTED,
                    false,
                );
                if enabled {
                    self.menu_hit(row, Action::Shortcut(item.key, item.shift));
                }
            }
        }
        if let Some((title, message, actions)) = dialog {
            self.hits.clear();
            self.canvas.fill(screen, [0., 0., 0., 0.55]);
            let panel = rect(screen.cx() - 332., screen.cy() - 100., 664., 200.);
            self.canvas.slate(panel, 1.4, 0.9);
            self.canvas.frame(panel);
            self.canvas.label(
                &title,
                rect(panel.x, panel.y + 20., panel.w, 40.),
                23.,
                GOLD,
            );
            self.canvas.label(
                message,
                rect(panel.x, panel.y + 67., panel.w, 40.),
                18.,
                TEXT,
            );
            let mut x = panel.cx() - actions.len() as f32 * 98.;
            for action in actions {
                let r = rect(x + 5., panel.bottom() - 68., 186., 44.);
                let install = action == UpdateAction::Install;
                self.canvas.button(r, install, r.has(self.mouse));
                self.canvas
                    .label(action.label(), r, 17., if install { INK } else { TEXT });
                self.menu_hit(r, Action::Update(action));
                x += 196.;
            }
        }
    }

    fn menu_hit(&mut self, rect: Rect, action: Action) {
        self.hits.push(Hit {
            rect,
            action,
            hint: String::new(),
        });
    }
}

#[cfg(all(test, feature = "desktop"))]
mod tests {
    use super::*;
    #[test]
    fn commands_have_unique_bindings_and_respect_play() {
        let mut e = Editor::new();
        let mut keys = BTreeSet::new();
        for (_, items) in GROUPS {
            assert!(!items[0].separator_before);
            for it in *items {
                assert!(keys.insert((it.key, it.shift)));
                assert_eq!(Item::binding(it.key, it.shift).unwrap().action, it.action);
            }
        }
        assert_eq!(e.shortcut('S', true), Some(Command::SaveAs));
        e.shortcut('3', false);
        assert_eq!(e.mode, Mode::Mixed);
        e.shortcut('e', true);
        assert_eq!(e.tool, Tool::Erase);
        e.shortcut('p', false);
        assert!(e.playing.is_some());
        assert_eq!(e.shortcut('n', false), None);
        e.shortcut('p', false);
        assert!(e.playing.is_some());
        e.shortcut('.', false);
        assert!(e.playing.is_none());
    }

    #[test]
    fn menu_clicks_and_update_dialog_do_not_paint_the_map() {
        let mut e = Editor::new();
        e.desktop_bar = true;
        e.updates = Some(updates::Updates::fixture());
        let draw = |e: &mut Editor| e.compose([1000, 680], 1., [0.; 3]);
        let click = |e: &mut Editor, action| {
            let r = e.hits.iter().find(|h| h.action == action).unwrap().rect;
            e.motion([r.cx(), r.cy()]);
            let command = e.press(false);
            e.release();
            command
        };
        draw(&mut e);
        click(&mut e, Action::Menu(Some(0)));
        draw(&mut e);
        let row = |key, shift| {
            e.hits
                .iter()
                .find(|hit| hit.action == Action::Shortcut(key, shift))
                .unwrap()
                .rect
        };
        let save = row('s', false);
        let save_as = row('s', true);
        let update = row('u', false);
        assert_eq!(save.bottom(), save_as.y);
        assert!(save_as.bottom() < update.y);
        e.motion([update.cx(), (save_as.bottom() + update.y) / 2.]);
        assert_eq!(e.hit().unwrap().action, Action::Menu(None));
        click(&mut e, Action::Shortcut('u', false));
        draw(&mut e);
        assert!(e.update_open() && e.hits.iter().all(|h| matches!(h.action, Action::Update(_))));
        assert!(e.shortcut('p', false).is_none() && e.playing.is_none());
        click(&mut e, Action::Update(UpdateAction::Later));
        assert!(!e.update_open() && !e.updates.as_ref().unwrap().notify());
        e.new_project();
        assert!(e.desktop_bar && e.updates.is_some());
        draw(&mut e);
        click(&mut e, Action::Menu(Some(0)));
        draw(&mut e);
        assert_eq!(
            click(&mut e, Action::Shortcut('o', false)),
            Some(Command::Open)
        );
        assert!(!e.dirty());
    }

    #[test]
    fn edit_menu_preserves_lospec_paste_target() {
        let mut e = Editor::new();
        e.desktop_bar = true;
        e.style_action(StyleAction::Open, Rect::default());
        e.style_action(StyleAction::Lospec, Rect::default());
        assert!(e.finding_palette());
        for action in [Action::Menu(Some(1)), Action::Shortcut('v', false)] {
            e.compose([1000, 680], 1., [0.; 3]);
            let r = e.hits.iter().find(|h| h.action == action).unwrap().rect;
            e.motion([r.cx(), r.cy()]);
            let result = e.press(false);
            if matches!(action, Action::Shortcut(_, _)) {
                assert_eq!(result, Some(Command::Paste));
            }
            assert!(e.finding_palette());
        }
        e.key("Ink3");
        assert_eq!(
            e.draft.as_ref().unwrap().lospec.as_ref().unwrap().query,
            "Ink3"
        );
        e.shortcut('f', false);
        assert!(e.search && !e.finding_palette());
    }

    #[test]
    fn cancelled_update_removes_the_staged_binary() {
        let mut e = Editor::new();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_owned();
        let mut updater = updates::Updates::fixture();
        updater.stage_fixture(dir);
        e.updates = Some(updater);
        assert!(e.poll_updates());
        e.cancel_restart();
        assert!(!e.poll_updates() && !path.exists());
        assert!(!e.finish_update(None));
    }
}
