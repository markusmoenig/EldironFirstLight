//! An explicit search is the only network operation. Closing the picker drops
//! its receiver, so late responses can't change a different style or project.
use crate::rpg_color::palette::{Palette, parse_lospec_palette, parse_suggestions};
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

type Results = Result<Vec<Palette>, String>;

#[derive(Default)]
pub(super) struct Search {
    pub query: String,
    pub entries: Vec<Palette>,
    pub message: String,
    pub page: usize,
    pub typing: bool,
    pending: Option<Receiver<Results>>,
}

impl Search {
    pub fn edit(&mut self, key: &str) {
        self.pending = None;
        self.entries.clear();
        self.message.clear();
        self.page = 0;
        self.typing = true;
        if key == "Backspace" {
            self.query.pop();
        } else {
            self.query.extend(
                key.chars()
                    .filter(|c| !c.is_control())
                    .take(160 - self.query.chars().count()),
            );
        }
    }
    pub fn submit(&mut self) {
        self.typing = false;
        let query = self.query.trim().to_string();
        if query.is_empty() {
            self.message = "Enter a palette name".into();
            return;
        }
        if self.pending.is_some() {
            return;
        }
        self.entries.clear();
        self.page = 0;
        self.message = "Searching Lospec…".into();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(lookup(&query));
        });
    }
    pub fn poll(&mut self) {
        let Some(rx) = &self.pending else { return };
        let response = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Search interrupted".into()),
            Ok(result) => result,
        };
        self.pending = None;
        self.message = match response {
            Ok(v) if v.is_empty() => "No match. Try the palette link.".into(),
            Ok(v) => {
                self.entries = v;
                String::new()
            }
            Err(msg) => msg,
        };
    }
}

fn get(agent: &ureq::Agent, url: &str) -> Result<Option<Vec<u8>>, String> {
    let mut response = match agent.get(url).call() {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(ureq::Error::StatusCode(429)) => return Err("Lospec is busy. Retry later.".into()),
        Err(_) => return Err("Could not reach Lospec.".into()),
    };
    response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_vec()
        .map(Some)
        .map_err(|_| "Could not read palette.".into())
}

// Accept only a slug from a pasted link. Never request a user-provided URL.
fn slug(query: &str) -> Result<Option<String>, String> {
    let lower = query.to_ascii_lowercase();
    let path = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let path = path.strip_prefix("www.").unwrap_or(path);
    let valid =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if let Some(tail) = path.strip_prefix("lospec.com/palette-list/") {
        let s = tail
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        let s = s.strip_suffix(".json").unwrap_or(s);
        return valid(s)
            .then(|| Some(s.to_owned()))
            .ok_or_else(|| "Invalid Lospec link.".into());
    }
    if query.contains("://") || path.starts_with("lospec.com/") {
        return Err("Use a Lospec palette link.".into());
    }
    let s = lower.split_whitespace().collect::<Vec<_>>().join("-");
    Ok(valid(&s).then_some(s))
}

fn lookup(query: &str) -> Results {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .into();
    let direct = slug(query)?;
    let mut error = None;
    if let Some(id) = direct {
        match get(
            &agent,
            &format!("https://lospec.com/palette-list/{id}.json"),
        ) {
            Ok(Some(bytes)) => {
                if let Some(p) = parse_lospec_palette(&bytes) {
                    return Ok(vec![p]);
                }
            }
            Ok(None) => (),
            Err(msg) => error = Some(msg),
        }
    }
    if query.contains("://") || query.contains("lospec.com/") {
        return error.map_or_else(|| Ok(vec![]), Err);
    }
    let term = percent_encoding::utf8_percent_encode(query, percent_encoding::NON_ALPHANUMERIC);
    let url = format!("https://api.lospec.com/palettes/suggest/{term}?format=expanded");
    let Some(bytes) = get(&agent, &url)? else {
        return error.map_or_else(|| Ok(vec![]), Err);
    };
    parse_suggestions(&bytes).ok_or_else(|| "Unreadable Lospec results.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lospec_names_and_links() {
        for text in [
            "ENDESGA 32",
            "endesga-32",
            "https://lospec.com/palette-list/endesga-32.json?x=2",
            "lospec.com/palette-list/endesga-32/",
        ] {
            assert_eq!(slug(text).unwrap().as_deref(), Some("endesga-32"));
        }
        assert!(slug("https://example.com/palette-list/red").is_err());
        assert!(slug("https://lospec.com/palette-list/../red").is_err());
    }
    #[test]
    fn editing_discards_old_responses() {
        let (tx, rx) = mpsc::channel();
        let mut s = Search {
            pending: Some(rx),
            ..Default::default()
        };
        tx.send(Err("stale".into())).unwrap();
        s.edit("new");
        s.poll();
        assert!(s.message.is_empty());
    }
}
