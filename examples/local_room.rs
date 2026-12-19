use eldiron_first_light::editor::Editor;
fn main() -> Result<(), String> {
    let mut e = Editor::new();
    if let Some(project) = std::env::args_os().nth(1) {
        e.load(&std::fs::read(project).map_err(|e| e.to_string())?)?;
    }
    eprintln!(
        "Local room on 127.0.0.1 ports 47301 and 47302. Send view or a JSON command followed by a newline."
    );
    e.host_local(std::path::Path::new("first-light.room"), [47301, 47302])
}
