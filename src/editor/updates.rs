//! Signed updates for the standalone Windows and Linux editors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum UpdateAction {
    Check,
    Install,
    Later,
    Close,
    Site,
    Apt,
    LinuxGuide,
    News,
}
impl UpdateAction {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Check => "Check for Updates…",
            Self::Install => "Update & Restart",
            Self::Later => "Later",
            Self::Close => "Close",
            Self::Site => "Downloads",
            Self::Apt => "APT instructions",
            Self::LinuxGuide => "Linux updates",
            Self::News => "News",
        }
    }
}

use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, SystemTime},
};
use tempfile::TempDir;

const BASE: &str = "https://eldiron.com/downloads/desktop/";
const MAX_SIZE: u64 = 256 * 1024 * 1024;
const INVALID: &str = "Update verification failed. Nothing was installed.";
const OFFLINE: &str = "Could not reach the update service. Try again later.";
const WRITE_ERROR: &str = "Cannot update this folder. Use the website download.";
const INSTALL_ERROR: &str = "Could not restart. Close other copies and try again.";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    windows: Artifact,
    linux: Artifact,
}

#[derive(Deserialize, Clone)]
struct Artifact {
    size: u64,
    sha256: String,
}

struct Release {
    version: Version,
    artifact: Artifact,
}

fn verify(bytes: &[u8], key: &[u8], current: &Version, windows: bool) -> Result<Option<Release>> {
    let signed: Envelope = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    let payload = STANDARD.decode(signed.payload).map_err(|_| INVALID)?;
    let signature = STANDARD.decode(signed.signature).map_err(|_| INVALID)?;
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&payload, &signature)
        .map_err(|_| INVALID)?;
    let manifest: Manifest = serde_json::from_slice(&payload).map_err(|_| INVALID)?;
    let version = Version::parse(&manifest.version).map_err(|_| INVALID)?;
    if !version.cmp_precedence(current).is_gt() {
        return Ok(None);
    }
    let artifact = if windows {
        manifest.windows
    } else {
        manifest.linux
    };
    if !(1..=MAX_SIZE).contains(&artifact.size) || artifact.sha256.len() != 64 {
        return Err(INVALID);
    }
    Ok(Some(Release { version, artifact }))
}

fn fetch(file: &str, timeout: u64) -> Result<ureq::Body> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        // Hosting moves can redirect the feed and the binaries independently.
        // Keep HTTPS on every hop and verify the signed payload before installing.
        .max_redirects(3)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .into();
    let response = agent
        .get(format!("{BASE}{file}"))
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|_| OFFLINE)?;
    if response.status() != 200 {
        return Err(OFFLINE);
    }
    Ok(response.into_body())
}

fn check() -> Result<Option<Release>> {
    check_for(
        &Version::parse(env!("CARGO_PKG_VERSION")).unwrap(),
        cfg!(windows),
    )
}

fn check_for(version: &Version, windows: bool) -> Result<Option<Release>> {
    let bytes = fetch("update.json", 12)?
        .into_with_config()
        .limit(16 * 1024)
        .read_to_vec()
        .map_err(|_| OFFLINE)?;
    let key = STANDARD
        .decode(include_str!("../../packaging/update-key.base64").trim())
        .map_err(|_| INVALID)?;
    verify(&bytes, &key, version, windows)
}

fn unpack(source: impl Read, mut output: impl Write, artifact: &Artifact) -> Result<()> {
    let mut input = flate2::read::GzDecoder::new(source).take(artifact.size + 1);
    let mut hasher = Sha256::new();
    let mut size = 0;
    let mut buffer = [0; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(|_| INVALID)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > artifact.size {
            return Err(INVALID);
        }
        hasher.update(&buffer[..n]);
        output.write_all(&buffer[..n]).map_err(|_| WRITE_ERROR)?;
    }
    if size != artifact.size || format!("{:x}", hasher.finalize()) != artifact.sha256 {
        return Err(INVALID);
    }
    Ok(())
}

struct Staged {
    dir: TempDir,
    sha256: String,
}

impl Staged {
    // The user can leave the save prompt open. Check the exact file again at restart.
    fn intact(&self) -> bool {
        let path = self.dir.path().join("new");
        if !path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= MAX_SIZE)
        {
            return false;
        }
        let Ok(file) = fs::File::open(path) else {
            return false;
        };
        let mut hash = Sha256::new();
        io::copy(&mut file.take(MAX_SIZE + 1), &mut hash).is_ok()
            && format!("{:x}", hash.finalize()) == self.sha256
    }
}

fn download(exe: &Path, artifact: &Artifact) -> Result<Staged> {
    let dir = tempfile::Builder::new()
        .prefix(".efl-")
        .tempdir_in(exe.parent().ok_or(WRITE_ERROR)?)
        .map_err(|_| WRITE_ERROR)?;
    let file = if cfg!(windows) {
        "windows.gz"
    } else {
        "linux.gz"
    };
    let input = fetch(file, 300)?.into_reader().take(MAX_SIZE);
    let mut staged = fs::File::create_new(dir.path().join("new")).map_err(|_| WRITE_ERROR)?;
    unpack(input, &mut staged, artifact)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staged
            .set_permissions(fs::Permissions::from_mode(0o755))
            .map_err(|_| WRITE_ERROR)?;
    }
    staged.sync_all().map_err(|_| WRITE_ERROR)?;
    Ok(Staged {
        dir,
        sha256: artifact.sha256.clone(),
    })
}

// Keep the working binary until the new process has started. Windows permits
// renaming a running executable but cannot delete it until the old process exits.
fn replace(exe: &Path, stage: &Path, launch: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let new = stage.join("new");
    #[cfg(windows)]
    let backup = exe.with_extension("exe.efl-previous");
    #[cfg(windows)]
    fs::rename(exe, &backup)?;
    #[cfg(not(windows))]
    let backup = stage.join("previous");
    #[cfg(not(windows))]
    fs::hard_link(exe, &backup)?;
    if let Err(error) = fs::rename(&new, exe).and_then(|_| launch()) {
        fs::rename(backup, exe)?;
        return Err(error);
    }
    Ok(())
}

fn background<T: Send + 'static>(
    job: impl FnOnce() -> Result<T> + Send + 'static,
) -> Receiver<Result<T>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(job());
    });
    rx
}

enum State {
    Checking(Receiver<Result<Option<Release>>>),
    Current,
    Available(Release),
    Downloading(Receiver<Result<Staged>>),
    WaitingForSave(Staged),
    Failed(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UpdateMethod {
    InApp,
    Apt,
    System,
}

impl UpdateMethod {
    fn linux(exe: &Path, root: &Path) -> Self {
        // A converted .deb can retain both the executable path and the APT
        // source. Require dpkg's own record before recommending APT.
        if exe == Path::new("/usr/bin/eldiron-first-light")
            && root.join("usr/bin/apt").is_file()
            && root
                .join("etc/apt/sources.list.d/eldiron-first-light.sources")
                .is_file()
            && fs::read_to_string(root.join("var/lib/dpkg/info/eldiron-first-light.list"))
                .is_ok_and(|list| list.lines().any(|file| Path::new(file) == exe))
        {
            return Self::Apt;
        }

        // Check the resolved executable, so a launcher symlink doesn't turn
        // a system installation into a portable one (or vice versa).
        if [
            "/usr",
            "/bin",
            "/sbin",
            "/opt",
            "/app",
            "/snap",
            "/nix/store",
        ]
        .iter()
        .any(|dir| exe.starts_with(dir))
        {
            Self::System
        } else {
            Self::InApp
        }
    }
}

pub(super) struct Updates {
    pub open: bool,
    state: State,
    exe: PathBuf,
    modified: SystemTime,
    method: UpdateMethod,
    dismissed: bool,
}

impl Updates {
    pub fn start() -> Option<Self> {
        if !cfg!(all(
            target_arch = "x86_64",
            any(target_os = "windows", target_os = "linux")
        )) {
            return None;
        }
        let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
        Some(Self {
            open: false,
            state: State::Checking(background(check)),
            modified: exe.metadata().ok()?.modified().ok()?,
            method: if cfg!(target_os = "linux") {
                UpdateMethod::linux(&exe, Path::new("/"))
            } else {
                UpdateMethod::InApp
            },
            exe,
            dismissed: false,
        })
    }

    pub fn notify(&self) -> bool {
        !self.dismissed && matches!(self.state, State::Available(_))
    }

    pub fn dialog(&self) -> (String, &'static str, Vec<UpdateAction>) {
        use UpdateAction::*;
        let title = format!("First Light updates  ·  v{}", env!("CARGO_PKG_VERSION"));
        let message = match &self.state {
            State::Checking(_) => "Checking for a new version…",
            State::Current => "You have the latest version.",
            State::Failed(reason) => return (title, reason, vec![Site, Close]),
            State::Downloading(_) => "Downloading and verifying the update…",
            State::WaitingForSave(_) => "Ready to restart.",
            State::Available(release) => {
                let title = format!("Eldiron: First Light v{}", release.version);
                let (message, primary) = match self.method {
                    UpdateMethod::Apt => ("Use your system’s software updater or APT.", Apt),
                    UpdateMethod::System => (
                        "Use your package manager or install the portable version.",
                        LinuxGuide,
                    ),
                    UpdateMethod::InApp => (
                        "Update First Light and reopen your project after restart.",
                        Install,
                    ),
                };
                return (title, message, vec![primary, News, Later]);
            }
        };
        (title, message, vec![Close])
    }

    pub fn action(&mut self, action: UpdateAction) {
        use UpdateAction::*;
        match action {
            Check => {
                self.open = true;
                if matches!(self.state, State::Current | State::Failed(_)) {
                    self.state = State::Checking(background(check));
                }
            }
            Later | Close => {
                self.open = false;
                self.dismissed = true;
                if matches!(self.state, State::Downloading(_)) {
                    // Dropping the receiver discards even a completed download.
                    self.state = State::Failed("Update cancelled.");
                }
            }
            News => {
                let _ = webbrowser::open("https://eldiron.com/news/");
            }
            Site => {
                let _ = webbrowser::open("https://eldiron.com/#downloads");
            }
            Apt if self.method == UpdateMethod::Apt => {
                let _ = webbrowser::open("https://eldiron.com/guide/updates/#debian-and-ubuntu");
            }
            LinuxGuide => {
                let _ = webbrowser::open("https://eldiron.com/guide/updates/#other-linux-packages");
            }
            Install if self.method == UpdateMethod::InApp => {
                if let State::Available(release) = &self.state {
                    let exe = self.exe.clone();
                    let artifact = release.artifact.clone();
                    self.state = State::Downloading(background(move || download(&exe, &artifact)));
                }
            }
            _ => {}
        }
    }

    // Return true only once, to start the editor's normal save/discard/cancel flow.
    pub fn poll(&mut self) -> bool {
        self.state = match &self.state {
            State::Checking(rx) => match rx.try_recv() {
                Ok(Ok(Some(release))) => State::Available(release),
                Ok(Ok(None)) => State::Current,
                Ok(Err(reason)) => State::Failed(reason),
                Err(TryRecvError::Empty) => return false,
                Err(_) => State::Failed(OFFLINE),
            },
            State::Downloading(rx) => match rx.try_recv() {
                Ok(Ok(dir)) => {
                    self.open = false;
                    self.state = State::WaitingForSave(dir);
                    return true;
                }
                Ok(Err(reason)) => State::Failed(reason),
                Err(TryRecvError::Empty) => return false,
                Err(_) => State::Failed(OFFLINE),
            },

            _ => return false,
        };
        false
    }

    pub fn cancel_restart(&mut self) {
        if matches!(self.state, State::WaitingForSave(_)) {
            self.state = State::Failed("Restart cancelled.");
        }
    }

    pub fn finish(&mut self, project: Option<&Path>) -> bool {
        let State::WaitingForSave(staged) = &self.state else {
            return false;
        };
        if !staged.intact() {
            self.state = State::Failed(INVALID);
            self.open = true;
            return false;
        }
        let result = (|| -> io::Result<()> {
            let lock = fs::File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(self.exe.with_extension("efl-update.lock"))?;
            lock.try_lock()?;
            if self.exe.metadata()?.modified()? != self.modified {
                return Err(io::Error::other(
                    "Another instance already updated First Light",
                ));
            }
            replace(&self.exe, staged.dir.path(), || {
                let mut app = Command::new(&self.exe);
                if let Some(path) = project {
                    app.arg("--").arg(path);
                }
                app.spawn().map(|_| ())
            })
        })();
        if let Err(error) = result {
            eprintln!("Could not restart Eldiron First Light: {error}");
            self.state = State::Failed(INSTALL_ERROR);
            self.open = true;
            return false;
        }
        true
    }
}

#[cfg(test)]
impl Updates {
    pub fn fixture() -> Self {
        Self {
            state: State::Available(Release {
                version: Version::new(1, 0, 0),
                artifact: Artifact {
                    size: 1,
                    sha256: String::new(),
                },
            }),
            open: false,
            exe: PathBuf::from("not-an-installed-executable"),
            modified: SystemTime::UNIX_EPOCH,
            method: UpdateMethod::InApp,
            dismissed: false,
        }
    }

    pub(super) fn stage_fixture(&mut self, dir: TempDir) {
        let (tx, rx) = mpsc::channel();
        tx.send(Ok(Staged {
            dir,
            sha256: String::new(),
        }))
        .unwrap();
        self.state = State::Downloading(rx);
        self.open = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use serde_json::json;

    #[test]
    #[ignore = "Live release smoke test. Set FL_VERIFY_LIVE_UPDATES to fetch both signed downloads."]
    fn published_updates_match_the_pinned_key_and_binaries() {
        if std::env::var_os("FL_VERIFY_LIVE_UPDATES").is_none() {
            return;
        }
        for (windows, file) in [(true, "windows.gz"), (false, "linux.gz")] {
            let release = check_for(&Version::new(0, 0, 0), windows).unwrap().unwrap();
            let input = fetch(file, 300).unwrap().into_reader().take(MAX_SIZE);
            unpack(input, io::sink(), &release.artifact).unwrap();
            eprintln!("Verified {file} for {}", release.version);
        }
    }

    #[test]
    fn signed_versions_choose_the_correct_platform_and_reject_tampering() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let public = key.public_key().as_ref();
        let payload = serde_json::to_vec(&json!({
            "version":"0.10.0",
            "windows":{"size":12,"sha256":"a".repeat(64)},
            "linux":{"size":17,"sha256":"b".repeat(64)},
        }))
        .unwrap();
        let mut envelope = json!({"payload":STANDARD.encode(&payload),
            "signature": STANDARD.encode(key.sign(&payload).as_ref())});
        let bytes = serde_json::to_vec(&envelope).unwrap();
        let current = Version::new(0, 9, 9);
        for (windows, size) in [(true, 12), (false, 17)] {
            let release = verify(&bytes, public, &current, windows).unwrap().unwrap();
            assert_eq!(release.artifact.size, size);
            assert!(
                verify(&bytes, public, &release.version, windows)
                    .unwrap()
                    .is_none()
            );
            assert!(
                verify(&bytes, public, &Version::new(1, 0, 0), windows)
                    .unwrap()
                    .is_none()
            );
        }
        assert!(verify(&bytes, &[0; 32], &current, true).is_err());
        envelope["payload"] = json!(STANDARD.encode(b"forged"));
        assert!(
            verify(
                &serde_json::to_vec(&envelope).unwrap(),
                public,
                &current,
                true
            )
            .is_err()
        );
    }

    #[test]
    fn download_checks_exact_size_hash_and_gzip_integrity() {
        let data = b"fixture";
        let mut zip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        zip.write_all(data).unwrap();
        let bytes = zip.finish().unwrap();
        let mut artifact = Artifact {
            size: data.len() as u64,
            sha256: format!("{:x}", Sha256::digest(data)),
        };
        let mut out = Vec::new();
        unpack(&bytes[..], &mut out, &artifact).unwrap();
        assert_eq!(out, data);
        assert!(unpack(&bytes[..bytes.len() - 1], io::sink(), &artifact).is_err());
        for size in [6, 8] {
            artifact.size = size;
            assert!(unpack(&bytes[..], io::sink(), &artifact).is_err());
        }
        artifact.size = 7;
        artifact.sha256 = "0".repeat(64);
        assert!(unpack(&bytes[..], io::sink(), &artifact).is_err());
    }

    #[test]
    fn replace_rolls_back_on_launch_error_and_only_changes_executable() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("Eldiron First Light.exe");
        let project = dir.path().join("project.efl");
        fs::write(&exe, b"old").unwrap();
        fs::write(&project, b"project").unwrap();
        for fail in [true, false] {
            let stage = tempfile::tempdir_in(dir.path()).unwrap();
            fs::write(stage.path().join("new"), b"new").unwrap();
            let result = replace(&exe, stage.path(), || {
                assert_eq!(fs::read(&exe).unwrap(), b"new");
                if fail {
                    Err(io::Error::other("failed"))
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.is_err(), fail);
            assert_eq!(fs::read(&exe).unwrap(), if fail { b"old" } else { b"new" });
            assert_eq!(fs::read(&project).unwrap(), b"project");
        }
    }

    #[test]
    fn staged_binary_must_still_match_after_the_save_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new");
        fs::write(&path, b"verified").unwrap();
        let staged = Staged {
            dir,
            sha256: format!("{:x}", Sha256::digest(b"verified")),
        };
        assert!(staged.intact());
        fs::write(&path, b"tampered").unwrap();
        let mut updates = Updates::fixture();
        updates.state = State::WaitingForSave(staged);
        assert!(!updates.finish(None));
        assert!(matches!(updates.state, State::Failed(INVALID)));
    }

    #[test]
    fn linux_checks_package_ownership_even_when_apt_files_are_present() {
        let tmp = tempfile::tempdir().unwrap();
        let detect = |path: &str| UpdateMethod::linux(Path::new(path), tmp.path());
        let write = |path: &str, contents: &str| {
            let file = tmp.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, contents).unwrap();
        };
        let exe = "/usr/bin/eldiron-first-light";
        let portable = "/home/player/eldiron-first-light/bin/eldiron-first-light";
        assert_eq!(detect(portable), UpdateMethod::InApp);
        assert_eq!(detect(exe), UpdateMethod::System);
        // Arch packages converted from the .deb can still ship the source.
        write(
            "etc/apt/sources.list.d/eldiron-first-light.sources",
            "Types: deb",
        );
        assert_eq!(detect(exe), UpdateMethod::System);
        write("usr/bin/apt", "");
        assert_eq!(detect(exe), UpdateMethod::System);
        let list = "var/lib/dpkg/info/eldiron-first-light.list";
        write(list, "/usr/bin/eldiron-first-light-old\n");
        assert_eq!(detect(exe), UpdateMethod::System);
        write(list, "/usr/bin\n/usr/bin/eldiron-first-light\n");
        assert_eq!(detect(exe), UpdateMethod::Apt);
        assert_eq!(detect(portable), UpdateMethod::InApp);
        assert_eq!(
            detect("/usr/local/bin/eldiron-first-light"),
            UpdateMethod::System
        );
        assert_eq!(
            detect("/opt/eldiron-first-light/bin/eldiron-first-light"),
            UpdateMethod::System
        );
        assert_eq!(
            detect("/home/player/usr/bin/eldiron-first-light"),
            UpdateMethod::InApp
        );
    }

    #[test]
    fn system_packages_never_start_a_self_update() {
        let updates = Updates::fixture();
        assert_eq!(updates.dialog().2[0].label(), "Update & Restart");
        for (method, action) in [
            (UpdateMethod::Apt, UpdateAction::Apt),
            (UpdateMethod::System, UpdateAction::LinuxGuide),
        ] {
            let mut updates = Updates::fixture();
            updates.method = method;
            assert!(updates.notify());
            updates.action(UpdateAction::Check);
            let (_, message, buttons) = updates.dialog();
            assert!(buttons[0] == action);
            assert!(!buttons.contains(&UpdateAction::Install));
            assert_eq!(message.contains("APT"), method == UpdateMethod::Apt);
            updates.action(UpdateAction::Install);
            assert!(matches!(updates.state, State::Available(_)));
            updates.action(UpdateAction::Later);
            assert!(!updates.open && !updates.notify());
        }
    }
}
