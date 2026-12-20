#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
mod desktop_menu;
use eldiron_first_light::editor::{Command, Display, Editor, TITLE};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
#[cfg(target_os = "macos")]
use winit::platform::macos::ActiveEventLoopExtMacOS;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{CursorIcon, Theme, Window, WindowId},
};

const LANTERN: &[u8] = include_bytes!("../apple/Assets.xcassets/AppIcon.appiconset/Mac-256@1x.png");

// Running from Cargo bypasses the Xcode app bundle and its icon catalog.
#[cfg(target_os = "macos")]
fn set_dock_icon() {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    if let Some(main) = MainThreadMarker::new()
        && let Some(icon) = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(LANTERN))
    {
        // SAFETY: winit resumes the application on the main thread. AppKit retains the image.
        unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&icon)) };
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::<(char, bool)>::with_user_event().build()?;
    let mut app = App {
        #[cfg(target_os = "macos")]
        proxy: Some(event_loop.create_proxy()),
        ..App::default()
    };
    if let Some(project) = std::env::args_os().skip(1).find(|arg| arg != "--") {
        app.open(PathBuf::from(project));
    }
    event_loop.run_app(&mut app)?;
    Ok(())
}

#[derive(Default)]
struct App {
    quitting: bool,
    #[cfg(target_os = "macos")]
    proxy: Option<winit::event_loop::EventLoopProxy<(char, bool)>>,
    #[cfg(target_os = "macos")]
    menu: Option<desktop_menu::EditorMenu>,
    window: Option<Arc<Window>>,
    display: Option<Display>,
    editor: Editor,
    modifiers: ModifiersState,
    file: Option<PathBuf>,
    clipboard: Option<arboard::Clipboard>,
    next_draw: Option<Instant>,
}

fn picker() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("First Light project", &["efl"])
}
impl App {
    fn open(&mut self, path: PathBuf) {
        match std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| self.editor.load(&bytes))
        {
            Ok(()) => {
                self.file = Some(path);
                self.editor.message("Project opened");
            }
            Err(e) => self.editor.message(format!("Open failed — {e}")),
        }
    }
    fn save(&mut self, save_as: bool) -> bool {
        let path = if !save_as { self.file.clone() } else { None }
            .or_else(|| picker().set_file_name("Adventure.efl").save_file());
        let Some(path) = path else { return false };
        if let Err(e) = std::fs::write(&path, self.editor.encode()) {
            self.editor.message(format!("Save failed — {e}"));
            return false;
        }
        self.file = Some(path);
        self.editor.saved();
        true
    }
    fn can_leave(&mut self) -> bool {
        self.editor.release();
        if !self.editor.dirty() {
            return true;
        }
        match rfd::MessageDialog::new()
            .set_title(TITLE)
            .set_description("Save changes to your adventure?")
            .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
                "Save".into(),
                "Discard".into(),
                "Cancel".into(),
            ))
            .show()
        {
            rfd::MessageDialogResult::Custom(s) if s == "Save" => self.save(false),
            rfd::MessageDialogResult::Custom(s) if s == "Discard" => true,
            rfd::MessageDialogResult::No => true,
            rfd::MessageDialogResult::Yes => self.save(false),
            _ => false,
        }
    }
    fn clipboard(&mut self, copy: bool) -> Result<(), String> {
        if self.clipboard.is_none() {
            self.clipboard = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        let cb = self.clipboard.as_mut().unwrap();
        if copy {
            let img = self.editor.copy();
            cb.set_image(arboard::ImageData {
                width: img.width() as usize,
                height: img.height() as usize,
                bytes: img.into_raw().into(),
            })
            .map_err(|e| e.to_string())?;
            self.editor.message("Frame copied");
        } else {
            let data = cb.get_image().map_err(|_| "Copy an image first")?;
            self.editor.paste(
                image::RgbaImage::from_raw(
                    data.width as u32,
                    data.height as u32,
                    data.bytes.into_owned(),
                )
                .ok_or("Invalid clipboard image")?,
            );
        }
        Ok(())
    }
    fn command(&mut self, cmd: Command) {
        self.editor.clear_keys();
        self.editor.release();
        match cmd {
            Command::New | Command::Blank => {
                if self.can_leave() {
                    self.file = None;
                    if cmd == Command::Blank {
                        self.editor.new_blank_project();
                    } else {
                        self.editor.new_project();
                    }
                }
            }
            Command::Open => {
                if self.can_leave()
                    && let Some(p) = picker().pick_file()
                {
                    self.open(p);
                }
            }
            Command::Quit => self.quitting = self.can_leave(),
            Command::Guide => {
                if webbrowser::open("https://eldiron.com/guide/").is_err() {
                    self.editor.message("Could not open the guide");
                }
            }
            Command::Save | Command::SaveAs => {
                self.save(cmd == Command::SaveAs);
            }
            Command::Undo | Command::Redo => self.editor.history(cmd == Command::Redo),
            Command::Paste if self.editor.finding_palette() => {
                match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(text) => self.editor.key(text.trim()),
                    Err(_) => self.editor.message("Copy a palette name or link"),
                }
            }
            Command::Copy | Command::Paste => {
                if let Err(e) = self.clipboard(cmd == Command::Copy) {
                    self.editor.message(e);
                }
            }
        }
    }
    fn shortcut(&mut self, key: char, shift: bool) {
        if self.editor.searching() {
            match key.to_ascii_lowercase() {
                'a' => self.editor.key("SelectAll"),
                'z' => self.editor.key(if shift { "Redo" } else { "Undo" }),
                'y' => self.editor.key("Redo"),
                'c' | 'x' | 'v' => {
                    if self.clipboard.is_none() {
                        self.clipboard = arboard::Clipboard::new().ok();
                    }
                    let Some(cb) = self.clipboard.as_mut() else {
                        return;
                    };
                    if key.eq_ignore_ascii_case(&'v') {
                        if let Ok(value) = cb.get_text() {
                            self.editor.insert_text(&value);
                        }
                    } else {
                        let text = self.editor.selected_text();
                        if !text.is_empty()
                            && cb.set_text(text.to_owned()).is_ok()
                            && key.eq_ignore_ascii_case(&'x')
                        {
                            self.editor.key("Delete");
                        }
                    }
                }
                _ => {}
            }
            return;
        }
        if key == 'q' && !shift && cfg!(target_os = "macos") {
            self.command(Command::Quit);
        } else if let Some(command) = self.editor.shortcut(key, shift) {
            self.command(command);
        }
    }
    fn keyboard(&mut self, event: winit::event::KeyEvent) {
        use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
        if event.state.is_pressed() && (self.modifiers.super_key() || self.modifiers.control_key())
        {
            if self.editor.searching()
                && let Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight) = event.logical_key
            {
                let end = event.logical_key == Key::Named(NamedKey::ArrowRight);
                self.editor.key(match (end, self.modifiers.shift_key()) {
                    (true, true) => "Shift+End",
                    (true, false) => "End",
                    (false, true) => "Shift+Home",
                    _ => "Home",
                });
                return;
            }
            if !event.repeat
                && let Key::Character(s) = event.key_without_modifiers()
                && let Some(key) = s.chars().next()
            {
                self.shortcut(key, self.modifiers.shift_key());
            }
            return;
        }
        let mut key = match event.logical_key {
            Key::Named(NamedKey::Home) => "Home".into(),
            Key::Named(NamedKey::End) => "End".into(),
            Key::Named(NamedKey::Delete) => "Delete".into(),
            Key::Character(c) if self.editor.searching() => c.to_string(),
            Key::Character(c) => c.to_lowercase(),
            Key::Named(NamedKey::Escape) => "Escape".into(),
            Key::Named(NamedKey::Tab) => "Tab".into(),
            Key::Named(NamedKey::Backspace) => "Backspace".into(),
            Key::Named(NamedKey::Enter) if self.modifiers.shift_key() => "Shift+Enter".into(),
            Key::Named(NamedKey::Enter) => "Enter".into(),
            Key::Named(NamedKey::ArrowLeft) => "Left".into(),
            Key::Named(NamedKey::ArrowRight) => "Right".into(),
            Key::Named(NamedKey::ArrowUp) => "Up".into(),
            Key::Named(NamedKey::ArrowDown) => "Down".into(),
            Key::Named(NamedKey::Space) => " ".into(),
            _ => return,
        };
        if event.state.is_pressed() {
            if self.editor.searching()
                && self.modifiers.shift_key()
                && matches!(
                    key.as_str(),
                    "Left" | "Right" | "Up" | "Down" | "Home" | "End"
                )
            {
                key.insert_str(0, "Shift+");
            }
            if event.repeat && !self.editor.searching() {
                return;
            }
            self.editor.key_down(&key);
        } else {
            self.editor.key_up(&key);
        }
    }
}
impl ApplicationHandler<(char, bool)> for App {
    fn user_event(&mut self, _: &ActiveEventLoop, (key, shift): (char, bool)) {
        self.shortcut(key, shift)
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        self.editor.start_desktop();
        #[cfg(target_os = "macos")]
        {
            event_loop.set_allows_automatic_window_tabbing(false);
            if let Some(proxy) = self.proxy.take() {
                self.menu = desktop_menu::attach(proxy);
            }
        }
        let attrs = Window::default_attributes()
            .with_title(TITLE)
            .with_theme(Some(Theme::Dark))
            .with_inner_size(LogicalSize::new(1280., 800.))
            .with_min_inner_size(LogicalSize::new(850., 580.));
        #[cfg(target_os = "macos")]
        set_dock_icon();
        #[cfg(not(target_os = "macos"))]
        let attrs =
            attrs.with_window_icon(image::load_from_memory(LANTERN).ok().and_then(|icon| {
                let (w, h) = (icon.width(), icon.height());
                winit::window::Icon::from_rgba(icon.into_rgba8().into_raw(), w, h).ok()
            }));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("Window creation failed"),
        );
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .expect("No display surface");
        self.display = Some(Display::new(&instance, surface).expect("GPU unavailable"));
        self.window = Some(window);
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => {
                if self.can_leave() {
                    event_loop.exit()
                }
            }
            WindowEvent::Focused(false) => {
                self.editor.clear_keys();
                self.modifiers = ModifiersState::default();
                self.editor.release();
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::KeyboardInput { event, .. } => self.keyboard(event),
            WindowEvent::CursorMoved { position, .. } => {
                self.editor
                    .motion(self.editor.to_ui([position.x as f32, position.y as f32]));
                window.set_cursor(if self.editor.resizing_plan() {
                    CursorIcon::NeswResize
                } else {
                    CursorIcon::Default
                });
            }
            WindowEvent::MouseInput { button, state, .. } => {
                if state == ElementState::Released {
                    self.editor.release()
                } else if let Some(cmd) = self.editor.press(button != MouseButton::Left) {
                    self.command(cmd)
                }
            }
            WindowEvent::MouseWheel { delta, .. } => match delta {
                MouseScrollDelta::LineDelta(_, y) => self.editor.scroll([0., y * 43.], true),
                MouseScrollDelta::PixelDelta(d) => {
                    let delta = self.editor.to_ui([d.x as f32, d.y as f32]);
                    self.editor.scroll(
                        delta,
                        self.modifiers.super_key() || self.modifiers.control_key(),
                    );
                }
            },
            WindowEvent::PinchGesture { delta, .. } => self.editor.magnify(1. + delta as f32),
            WindowEvent::RedrawRequested => {
                let movement = self.editor.keyboard_movement();
                self.editor.render(
                    self.display.as_mut().unwrap(),
                    window.inner_size().into(),
                    window.scale_factor() as f32,
                    movement,
                );
                self.next_draw = Some(
                    Instant::now()
                        + Duration::from_millis(if self.editor.walking() { 16 } else { 33 }),
                );
            }
            WindowEvent::Resized(_) => window.request_redraw(),
            _ => (),
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.editor.poll_updates() {
            if self.can_leave() {
                self.quitting = self.editor.finish_update(self.file.as_deref());
            } else {
                self.editor.cancel_restart();
            }
        }
        if self.quitting {
            event_loop.exit();
            return;
        }
        let next = self.next_draw.unwrap_or_else(Instant::now);
        if let Some(w) = &self.window
            && Instant::now() >= next
        {
            w.request_redraw();
            self.next_draw = Some(Instant::now() + Duration::from_millis(50));
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_draw.unwrap_or(next)));
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
#[ignore = "Requires a disposable clipboard. Run packaging/test-clipboard.sh on Linux."]
fn linux_desktop_clipboard() {
    use std::io::Write;
    use std::process::{Command as Process, Stdio};

    let wayland = match std::env::var("FL_CLIPBOARD_TEST").as_deref() {
        Ok("wayland") => true,
        Ok("x11") => false,
        _ => return,
    };
    assert_eq!(std::env::var_os("WAYLAND_DISPLAY").is_some(), wayland);
    assert_eq!(std::env::var_os("DISPLAY").is_none(), wayland);
    // Exchange data with a second process. A same-process round trip can
    // otherwise succeed entirely in the clipboard library's local cache.
    let client = |image: bool, read: bool| {
        let mime = if image {
            "image/png"
        } else if wayland {
            "text/plain;charset=utf-8"
        } else {
            "UTF8_STRING"
        };
        if wayland {
            let mut cmd = Process::new(if read { "wl-paste" } else { "wl-copy" });
            if read {
                cmd.arg("--no-newline");
            }
            cmd.args(["--type", mime]);
            cmd
        } else {
            let mut cmd = Process::new("xclip");
            cmd.args([
                "-selection",
                "clipboard",
                "-target",
                mime,
                if read { "-out" } else { "-in" },
            ]);
            cmd
        }
    };
    let read = |image| {
        let out = client(image, true).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    let write = |image, bytes: &[u8]| {
        let mut child = client(image, false).stdin(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        assert!(child.wait().unwrap().success());
    };
    let mut app = App::default();
    let mut frame = app.editor.copy();
    app.shortcut('c', false);
    assert_eq!(
        image::load_from_memory(&read(true)).unwrap().into_rgba8(),
        frame
    );
    frame.put_pixel(0, 0, image::Rgba([42, 90, 180, 123]));
    let mut png = std::io::Cursor::new(Vec::new());
    frame.write_to(&mut png, image::ImageFormat::Png).unwrap();
    write(true, png.get_ref());
    app.shortcut('v', false);
    assert_eq!(app.editor.copy(), frame);

    app.shortcut('f', false);
    assert!(app.editor.searching());
    app.editor.insert_text("Torch");
    app.shortcut('a', false);
    app.shortcut('x', false);
    assert_eq!(read(false), b"Torch");
    write(false, "Café".as_bytes());
    app.shortcut('v', false);
    app.shortcut('a', false);
    assert_eq!(app.editor.selected_text(), "Café");
    app.shortcut('c', false);
    assert_eq!(read(false), "Café".as_bytes());
}
