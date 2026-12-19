use super::Editor;

// Both native hosts send key names. Keep the bindings for taps and held
// movement together so a future settings panel can remap the same actions.
const FORWARD: &[&str] = &["w", "Up"];
const BACKWARD: &[&str] = &["s", "Down"];
const TURN_LEFT: &[&str] = &["a", "Left", "j"];
const TURN_RIGHT: &[&str] = &["d", "Right", "l"];
const STRAFE_LEFT: &[&str] = &["q"];
const STRAFE_RIGHT: &[&str] = &["e"];
const USE: &[&str] = &["f"];

impl Editor {
    pub fn key_down(&mut self, key: &str) {
        if !self.searching() && !self.held.insert(key.to_owned()) {
            return;
        }
        self.key(key);
    }

    pub fn key_up(&mut self, key: &str) {
        self.held.remove(key);
    }

    pub fn clear_keys(&mut self) {
        self.held.clear();
    }

    pub fn keyboard_movement(&self) -> [f32; 3] {
        let pressed = |keys: &[&str]| keys.iter().any(|key| self.held.contains(*key)) as i32;
        let axis = |positive, negative| (pressed(positive) - pressed(negative)) as f32;
        let forward = axis(FORWARD, BACKWARD);
        if !self.walking() {
            // Preserve WASD panning and E for the eraser in Plan.
            return [forward, axis(&["d"], &["a"]), 0.];
        }
        [
            forward,
            axis(STRAFE_RIGHT, STRAFE_LEFT),
            axis(TURN_RIGHT, TURN_LEFT),
        ]
    }

    pub(super) fn walk_key(&mut self, key: &str) -> bool {
        // Give even a tap between two frames a small turn.
        if TURN_LEFT.contains(&key) {
            self.camera.yaw -= 3_f32.to_radians();
        } else if TURN_RIGHT.contains(&key) {
            self.camera.yaw += 3_f32.to_radians();
        } else if key == "h" && self.playing.is_some() {
            self.cast();
        } else if USE.contains(&key) {
            self.interact();
        } else {
            return STRAFE_LEFT.contains(&key) || STRAFE_RIGHT.contains(&key);
        }
        true
    }
}
