//! Single-owner bridge. The Swift view calls these on its main thread and
//! keeps the CAMetalLayer alive until after fl_destroy.
use super::*;
use std::ffi::{CStr, c_char, c_void};
struct Host {
    editor: Editor,
    display: Display,
    output: Vec<u8>,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fl_create(layer: *mut c_void) -> *mut Host {
    let instance = wgpu::Instance::default();
    let Ok(surface) = (unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer))
    }) else {
        return std::ptr::null_mut();
    };
    let Ok(display) = Display::new(&instance, surface) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(Host {
        editor: Editor::new(),
        display,
        output: Vec::new(),
    }))
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_destroy(host: *mut Host) {
    unsafe { drop(Box::from_raw(host)) }
}
#[unsafe(no_mangle)]
extern "C" fn fl_render(host: &mut Host, width: u32, height: u32, scale: f32) {
    let movement = host.editor.keyboard_movement();
    host.editor
        .render(&mut host.display, [width, height], scale, movement);
}
#[unsafe(no_mangle)]
extern "C" fn fl_pointer(host: &mut Host, phase: u32, x: f32, y: f32) -> u32 {
    let e = &mut host.editor;
    e.motion(e.to_ui([x, y]));
    match phase {
        1 | 3 => {
            let command = e.press(phase == 3);
            return host_command(e, command);
        }
        2 => e.release(),
        _ => (),
    }
    0
}

#[unsafe(no_mangle)]
extern "C" fn fl_shortcut(host: &mut Host, key: u32, shift: bool) -> u32 {
    let Some(key) = char::from_u32(key) else {
        return 0;
    };
    let command = host.editor.shortcut(key, shift);
    host_command(&mut host.editor, command)
}

// The discriminants match FLCommand in EditorBridge.h.
fn host_command(e: &mut Editor, command: Option<Command>) -> u32 {
    match command {
        Some(Command::New) => 1,
        Some(Command::Blank) => 11,
        Some(Command::Open) => 2,
        Some(Command::Save) => 3,
        Some(Command::Copy) => 4,
        Some(Command::Paste) => 5,
        Some(Command::Undo | Command::Redo) => {
            e.history(command == Some(Command::Redo));
            0
        }
        Some(Command::Guide) => 9,
        Some(Command::SaveAs) => 10,
        Some(Command::Quit) => 0,
        None if cfg!(target_os = "macos") => 0,
        None if e.renaming() => 7,
        None if e.finding_palette() => {
            if let Some(search) = e.draft.as_mut().and_then(|d| d.lospec.as_mut())
                && search.typing
            {
                *search = lospec::Search::default();
                return 8;
            }
            0
        }
        None if e.searching() => 6,
        None => 0,
    }
}
#[unsafe(no_mangle)]
extern "C" fn fl_scroll(
    host: &mut Host,
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    precise: bool,
    zoom: bool,
) {
    let e = &mut host.editor;
    if e.drag.is_some() {
        return;
    }
    e.motion(e.to_ui([x, y]));
    let delta = if precise {
        e.to_ui([dx, dy])
    } else {
        [0., dy * 43.]
    };
    e.scroll(delta, zoom || !precise);
}
#[unsafe(no_mangle)]
extern "C" fn fl_magnify(host: &mut Host, x: f32, y: f32, factor: f32) {
    let e = &mut host.editor;
    if e.drag.is_some() {
        return;
    }
    e.motion(e.to_ui([x, y]));
    e.magnify(factor);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_key(host: &mut Host, key: *const c_char, phase: u32) {
    if let Ok(s) = unsafe { CStr::from_ptr(key) }.to_str() {
        match phase {
            1 => host.editor.key_down(s),
            2 => host.editor.key_up(s),
            _ => host.editor.key(s),
        }
    }
}
#[unsafe(no_mangle)]
extern "C" fn fl_editing(host: &Host) -> bool {
    host.editor.searching()
}

#[unsafe(no_mangle)]
extern "C" fn fl_selection(host: &mut Host) -> *const c_char {
    host.output = host.editor.selected_text().as_bytes().to_vec();
    host.output.push(0);
    host.output.as_ptr().cast()
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_insert_text(host: &mut Host, text: *const c_char) {
    if let Ok(s) = unsafe { CStr::from_ptr(text) }.to_str() {
        host.editor.insert_text(s);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_input(host: &mut Host) -> *const c_char {
    host.output = host
        .editor
        .input_value()
        .unwrap_or_default()
        .as_bytes()
        .to_vec();
    host.output.push(0);
    host.output.as_ptr().cast()
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_commit_input(host: &mut Host, text: *const c_char) {
    let e = &mut host.editor;
    if !e.renaming() {
        return;
    }
    if let Ok(text) = unsafe { CStr::from_ptr(text) }.to_str() {
        if Some(text) == e.input_value() {
            e.finish_name(false);
            return;
        }
        e.key("SelectAll");
        e.key("Backspace");
        e.insert_text(text);
        e.finish_name(true);
    }
}
#[unsafe(no_mangle)]
extern "C" fn fl_clear_keys(host: &mut Host) {
    host.editor.clear_keys();
}
#[unsafe(no_mangle)]
extern "C" fn fl_dirty(host: &Host) -> bool {
    host.editor.dirty()
}
#[unsafe(no_mangle)]
extern "C" fn fl_reset(host: &mut Host, blank: bool) {
    if blank {
        host.editor.new_blank_project()
    } else {
        host.editor.new_project()
    }
}
#[unsafe(no_mangle)]
extern "C" fn fl_saved(host: &mut Host) {
    host.editor.saved();
}
#[unsafe(no_mangle)]
extern "C" fn fl_bytes(host: &mut Host, art: bool, len: &mut usize) -> *const u8 {
    host.editor.release();
    host.output = if art {
        let mut png = std::io::Cursor::new(Vec::new());
        if host
            .editor
            .copy()
            .write_to(&mut png, image::ImageFormat::Png)
            .is_err()
        {
            *len = 0;
            return std::ptr::null();
        }
        png.into_inner()
    } else {
        host.editor.encode()
    };
    *len = host.output.len();
    host.output.as_ptr()
}
#[unsafe(no_mangle)]
unsafe extern "C" fn fl_read(host: &mut Host, art: bool, data: *const u8, len: usize) -> bool {
    if data.is_null() || len == 0 {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    if art {
        if let Ok(img) = image::load_from_memory(bytes) {
            host.editor.paste(img.into_rgba8());
            true
        } else {
            false
        }
    } else {
        host.editor.load(bytes).is_ok()
    }
}
