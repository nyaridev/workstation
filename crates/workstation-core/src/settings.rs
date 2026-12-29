//! Settings: how the app looks and behaves, each workstation's list filters and pinned projects, what Cleanup looks for,
//! and the side panels' widths, saved as `settings.json` in the app's config folder. A missing or wrong field takes its default, so older files still load.

// ── Imports ───────────────────────────────
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use std::{fs, thread};

use crate::cleanup::checked_name;

// ── Constants ─────────────────────────────
const FILE_NAME: &str = "settings.json";
const TEMP_NAME: &str = "settings.json.tmp";
/// Where a file goes that isn't settings at all, so the next save doesn't destroy it.
const BROKEN_NAME: &str = "settings.broken.json";
/// How often a file that's there but can't be read is tried again, and how long after.
const RETRIES: usize = 10;
const RETRY: Duration = Duration::from_millis(50);

// ── State ─────────────────────────────────
/// The files the window started without, since they couldn't be read: all it could save is built on the defaults.
static UNREAD: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

// ── Types ─────────────────────────────────
/// Everything the app remembers besides the workstation list.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub look: Look,
    pub preferences: Preferences,
    /// Each workstation's list filters by its root, kept as the list saves them; it checks them on load.
    pub filters: Map<String, Value>,
    /// Each workstation's pinned projects by its root, as their paths in it. One that's gone stays, in case it's back.
    pub pins: BTreeMap<String, Vec<String>>,
    /// The width in px the user dragged each side panel to ("history", "milestones"); absent means the default.
    pub panel_widths: BTreeMap<String, u32>,
    pub cleanup: Cleanup,
}

/// What Cleanup looks for, where it isn't as the app has it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cleanup {
    /// The user's own names, the newest first.
    pub own: Vec<Own>,
    /// The app's own rules turned on or off, by their id.
    pub switched: BTreeMap<String, bool>,
}

/// A file or folder name the user added.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Own {
    pub name: String,
    /// It counts only next to this; anywhere when it's empty.
    pub beside: String,
}

impl Own {
    /// What sets it apart from every other rule.
    pub fn id(&self) -> String {
        format!("own/{}/{}", self.name, self.beside)
    }
}

/// Light or dark; `System` follows the system's own setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// How the window looks.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub theme: Theme,
    /// The system's own title bar instead of the app's; applies at the next start.
    pub native_frame: bool,
    /// A bar behind each project in the list, longer the larger it is.
    pub size_bars: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self { theme: Theme::System, native_frame: false, size_bars: true }
    }
}

/// How the app behaves.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    /// Look for a newer release at start and every 6 hours.
    pub check_for_updates: bool,
    /// Start, minimized, when the user signs in.
    pub start_with_system: bool,
    /// Closing the window hides it in the tray; Quit is in the tray icon's menu.
    pub close_to_tray: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { check_for_updates: true, start_with_system: false, close_to_tray: true }
    }
}

// ── Private helpers ───────────────────────
// The switch at `key`, or its default when it's missing or isn't one.
fn switch(saved: &Value, key: &str, default: bool) -> bool {
    saved.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn look_of(saved: &Value) -> Look {
    let default = Look::default();
    let theme = match saved.get("theme").and_then(Value::as_str) {
        Some("light") => Theme::Light,
        Some("dark") => Theme::Dark,
        _ => Theme::System,
    };
    Look {
        theme,
        native_frame: switch(saved, "nativeFrame", default.native_frame),
        size_bars: switch(saved, "sizeBars", default.size_bars),
    }
}

fn preferences_of(saved: &Value) -> Preferences {
    let default = Preferences::default();
    Preferences {
        check_for_updates: switch(saved, "checkForUpdates", default.check_for_updates),
        start_with_system: switch(saved, "startWithSystem", default.start_with_system),
        close_to_tray: switch(saved, "closeToTray", default.close_to_tray),
    }
}

// The user's own names are checked again: anyone can edit the file, and one of them could match everything.
fn cleanup_of(saved: &Value) -> Cleanup {
    let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let own = saved["own"].as_array().into_iter().flatten();
    let own =
        own.filter_map(|own| Some(Own { name: checked_name(&text(own, "name")).ok()?, beside: text(own, "beside") }));
    let switched = saved["switched"].as_object().into_iter().flatten();
    Cleanup {
        own: own.collect(),
        switched: switched.filter_map(|(id, on)| Some((id.clone(), on.as_bool()?))).collect(),
    }
}

fn settings_of(saved: &Value) -> Settings {
    let width = |value: &Value| value.as_u64().and_then(|px| u32::try_from(px).ok()).filter(|px| *px > 0);
    let widths = saved["panelWidths"].as_object().into_iter().flatten();
    let paths = |value: &Value| Some(value.as_array()?.iter().filter_map(Value::as_str).map(String::from).collect());
    let pins = saved["pins"].as_object().into_iter().flatten();
    Settings {
        look: look_of(&saved["look"]),
        preferences: preferences_of(&saved["preferences"]),
        filters: saved["filters"].as_object().cloned().unwrap_or_default(),
        pins: pins.filter_map(|(root, value)| Some((root.clone(), paths(value)?))).collect(),
        panel_widths: widths.filter_map(|(panel, value)| Some((panel.clone(), width(value)?))).collect(),
        cleanup: cleanup_of(&saved["cleanup"]),
    }
}

/// The text of a file the app saved, or `None` when there's none yet. One that another program holds for a moment, such
/// as a virus scanner, is tried again for half a second.
pub(crate) fn text_of(path: &Path) -> io::Result<Option<String>> {
    let mut tries = 0..RETRIES;
    loop {
        match fs::read_to_string(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) if e.kind() != ErrorKind::InvalidData && tries.next().is_some() => thread::sleep(RETRY),
            text => return text.map(Some),
        }
    }
}

// Writes a temp file and renames it over the old one, so a crash never leaves half a file.
fn save(config_dir: &Path, settings: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let (path, temp) = (config_dir.join(FILE_NAME), config_dir.join(TEMP_NAME));
    fs::create_dir_all(config_dir)
        .and_then(|()| fs::write(&temp, text + "\n"))
        .and_then(|()| fs::rename(&temp, &path))
        .map_err(|e| format!("Can't save {}: {e}", path.display()))
}

// Reads the settings, runs `edit` on them and saves them. One at a time: each save is a job of its own, and two that
// overlap would each write the file without the other's change.
fn change(config_dir: &Path, edit: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut settings = read(config_dir)?;
    edit(&mut settings);
    save(config_dir, &settings)?;
    Ok(settings)
}

// ── Public API ────────────────────────────
/// The saved settings, or the defaults when there are none yet. A file that isn't JSON is put aside and gives the
/// defaults too; one that's there but can't be read is an error, so nothing is saved over it.
pub fn read(config_dir: &Path) -> Result<Settings, String> {
    let path = config_dir.join(FILE_NAME);
    if UNREAD.lock().unwrap_or_else(PoisonError::into_inner).contains(&path) {
        let path = path.display();
        return Err(format!("{path} couldn't be read at the start, so it's kept as it is. Restart Workstation."));
    }
    let saved: Option<Value> = match text_of(&path) {
        Ok(None) => return Ok(Settings::default()),
        Ok(Some(text)) => serde_json::from_str(&text).ok(),
        Err(e) if e.kind() == ErrorKind::InvalidData => None,
        Err(e) => return Err(format!("Can't read {}: {e}", path.display())),
    };
    let Some(saved) = saved else {
        let aside = fs::rename(&path, config_dir.join(BROKEN_NAME));
        return aside
            .map(|()| Settings::default())
            .map_err(|e| format!("{} is damaged and can't be put aside: {e}", path.display()));
    };
    Ok(settings_of(&saved))
}

/// The settings the window starts with. When they can't be read it has the defaults, so from then on nothing is saved:
/// one change would take all of them along.
pub fn load(config_dir: &Path) -> Result<Settings, String> {
    read(config_dir).inspect_err(|_| {
        UNREAD.lock().unwrap_or_else(PoisonError::into_inner).push(config_dir.join(FILE_NAME));
    })
}

/// Saves a new look and returns the settings.
pub fn set_look(config_dir: &Path, look: Look) -> Result<Settings, String> {
    change(config_dir, |settings| settings.look = look)
}

/// Changes the saved preferences and returns the settings.
pub fn set_preferences(config_dir: &Path, edit: impl FnOnce(&mut Preferences)) -> Result<Settings, String> {
    change(config_dir, |settings| edit(&mut settings.preferences))
}

/// Saves what Cleanup looks for and returns the settings.
pub fn set_cleanup(config_dir: &Path, cleanup: Cleanup) -> Result<Settings, String> {
    change(config_dir, |settings| settings.cleanup = cleanup)
}

/// Saves one workstation's list filters and returns the settings.
pub fn set_filters(config_dir: &Path, root: &str, filters: Value) -> Result<Settings, String> {
    change(config_dir, |settings| _ = settings.filters.insert(root.to_string(), filters))
}

/// Saves one workstation's pinned projects and returns the settings.
pub fn set_pins(config_dir: &Path, root: &str, pins: Vec<String>) -> Result<Settings, String> {
    change(config_dir, |settings| _ = settings.pins.insert(root.to_string(), pins))
}

/// Saves a side panel's width, or forgets it (back to the default) with None, and returns the settings.
pub fn set_panel_width(config_dir: &Path, panel: &str, width: Option<u32>) -> Result<Settings, String> {
    let edit = |settings: &mut Settings| match width {
        Some(width) => _ = settings.panel_widths.insert(panel.to_string(), width),
        None => _ = settings.panel_widths.remove(panel),
    };
    change(config_dir, edit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Temp;

    fn load(config_dir: &Path) -> Settings {
        super::load(config_dir).unwrap()
    }

    #[test]
    fn defaults_when_missing_or_broken() {
        let temp = Temp::new();
        assert_eq!(load(&temp.0), Settings::default());
        let preferences = load(&temp.0).preferences;
        assert!(preferences.check_for_updates, "updates are checked unless turned off");
        assert!(!preferences.start_with_system, "starting with the system is the user's choice");
        assert!(preferences.close_to_tray);
        temp.file(FILE_NAME, "{ not json");
        assert_eq!(load(&temp.0), Settings::default());
    }

    #[test]
    #[cfg(windows)]
    fn a_file_held_for_a_moment_is_read_after_it() {
        let temp = Temp::new();
        set_pins(&temp.0, "D:/one", vec!["tools/a/".into()]).unwrap();
        let held = temp.hold(FILE_NAME);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(150));
                drop(held);
            });
            set_panel_width(&temp.0, "history", Some(640)).unwrap();
        });
        let saved = load(&temp.0);
        assert!(saved.pins.contains_key("D:/one"), "the change was saved over the defaults");
        assert_eq!(saved.panel_widths["history"], 640);
    }

    #[test]
    #[cfg(windows)]
    fn a_file_that_cant_be_read_is_never_saved_over() {
        let temp = Temp::new();
        set_pins(&temp.0, "D:/one", vec!["tools/a/".into()]).unwrap();
        let before = fs::read(temp.0.join(FILE_NAME)).unwrap();
        let held = temp.hold(FILE_NAME);
        assert!(set_look(&temp.0, Look::default()).is_err());
        assert!(super::load(&temp.0).is_err());
        drop(held);
        // The window has the defaults by now: its pins would replace the saved ones.
        assert!(set_pins(&temp.0, "D:/one", vec!["tools/b/".into()]).is_err());
        assert_eq!(fs::read(temp.0.join(FILE_NAME)).unwrap(), before);
    }

    #[test]
    fn a_broken_file_is_put_aside() {
        for broken in [&b"{ not json"[..], &[0xff, 0xfe, 0x00]] {
            let temp = Temp::new();
            fs::write(temp.0.join(FILE_NAME), broken).unwrap();
            // Twice: the second save must not take the kept file's place.
            set_look(&temp.0, Look::default()).unwrap();
            set_look(&temp.0, Look::default()).unwrap();
            assert_eq!(fs::read(temp.0.join(BROKEN_NAME)).unwrap(), broken);
        }
    }

    #[test]
    fn missing_fields_take_their_defaults() {
        let temp = Temp::new();
        temp.file(FILE_NAME, r#"{ "look": { "nativeFrame": true } }"#);
        assert_eq!(load(&temp.0).look, Look { native_frame: true, ..Look::default() });
        temp.file(FILE_NAME, r#"{ "preferences": { "checkForUpdates": false } }"#);
        let preferences = load(&temp.0).preferences;
        assert!(!preferences.check_for_updates && !preferences.start_with_system && preferences.close_to_tray);
    }

    #[test]
    fn a_wrong_field_takes_its_default_and_leaves_the_rest() {
        let temp = Temp::new();
        temp.file(
            FILE_NAME,
            r#"{ "look": { "theme": "sepia", "nativeFrame": true, "glow": 3 },
                 "preferences": { "checkForUpdates": false, "closeToTray": "yes" },
                 "pins": { "D:/one": ["tools/a/", 3], "D:/two": "all" },
                 "panelWidths": { "history": 640, "milestones": "wide" } }"#,
        );
        let saved = load(&temp.0);
        assert_eq!(saved.look, Look { native_frame: true, ..Look::default() });
        assert_eq!(saved.preferences, Preferences { check_for_updates: false, ..Preferences::default() });
        assert_eq!(saved.panel_widths, BTreeMap::from([("history".to_string(), 640)]));
        assert_eq!(saved.pins, BTreeMap::from([("D:/one".to_string(), vec!["tools/a/".to_string()])]));
    }

    #[test]
    fn set_look_saves_and_reloads() {
        let temp = Temp::new();
        let dir = temp.0.join("config");
        let look = Look { theme: Theme::Dark, native_frame: true, size_bars: false };
        assert_eq!(set_look(&dir, look.clone()).unwrap().look, look);
        assert_eq!(load(&dir).look, look);
        assert!(!dir.join(TEMP_NAME).exists());
    }

    #[test]
    fn filters_are_kept_per_workstation() {
        let temp = Temp::new();
        let look = Look { theme: Theme::Dark, native_frame: true, size_bars: false };
        set_look(&temp.0, look.clone()).unwrap();
        set_filters(&temp.0, "D:/one", serde_json::json!({ "sort": "edited", "tags": ["game"] })).unwrap();
        set_filters(&temp.0, "D:/two", serde_json::json!({ "sort": "name" })).unwrap();
        set_filters(&temp.0, "D:/one", serde_json::json!({ "sort": "name" })).unwrap();
        let saved = load(&temp.0);
        assert_eq!(saved.filters["D:/one"], serde_json::json!({ "sort": "name" }), "the newest replaces the old");
        assert_eq!(saved.filters["D:/two"], serde_json::json!({ "sort": "name" }));
        assert_eq!(saved.look, look, "the rest stays");
    }

    #[test]
    fn pins_are_kept_per_workstation() {
        let temp = Temp::new();
        set_pins(&temp.0, "D:/one", vec!["tools/a/".into(), "apps/b/".into()]).unwrap();
        set_pins(&temp.0, "D:/two", vec!["tools/a/".into()]).unwrap();
        set_pins(&temp.0, "D:/one", vec!["apps/b/".into()]).unwrap();
        let pins = load(&temp.0).pins;
        assert_eq!(
            (pins["D:/one"].as_slice(), pins["D:/two"].as_slice()),
            (&["apps/b/".into()][..], &["tools/a/".into()][..])
        );
    }

    #[test]
    fn what_cleanup_looks_for_is_kept_and_a_name_that_takes_everything_is_not() {
        let temp = Temp::new();
        let own = |name: &str, beside: &str| Own { name: name.into(), beside: beside.into() };
        let kept =
            Cleanup { own: vec![own("*.bak", ""), own("tmp", "a.json")], switched: [("rust".into(), false)].into() };
        assert_eq!(set_cleanup(&temp.0, kept.clone()).unwrap().cleanup, kept);
        assert_eq!(load(&temp.0).cleanup, kept);
        temp.file(
            FILE_NAME,
            r#"{ "cleanup": { "own": [{ "name": "*" }, { "name": "tmp" }, 3], "switched": { "rust": "no", "node": false } } }"#,
        );
        let expected = Cleanup { own: vec![own("tmp", "")], switched: [("node".into(), false)].into() };
        assert_eq!(load(&temp.0).cleanup, expected);
    }

    #[test]
    fn panel_widths_are_saved_and_forgotten() {
        let temp = Temp::new();
        set_panel_width(&temp.0, "history", Some(640)).unwrap();
        set_panel_width(&temp.0, "milestones", Some(480)).unwrap();
        set_panel_width(&temp.0, "history", None).unwrap();
        assert_eq!(load(&temp.0).panel_widths, BTreeMap::from([("milestones".to_string(), 480)]));
    }

    #[test]
    fn saves_at_the_same_time_keep_each_others_changes() {
        for _ in 0..20 {
            let temp = Temp::new();
            set_pins(&temp.0, "D:/old", vec!["tools/a/".into()]).unwrap();
            std::thread::scope(|scope| {
                scope.spawn(|| set_pins(&temp.0, "D:/one", vec!["apps/b/".into()]).unwrap());
                scope.spawn(|| set_filters(&temp.0, "D:/one", serde_json::json!({ "sort": "name" })).unwrap());
                scope.spawn(|| set_panel_width(&temp.0, "history", Some(640)).unwrap());
            });
            let saved = load(&temp.0);
            assert_eq!(saved.pins.keys().collect::<Vec<_>>(), ["D:/old", "D:/one"]);
            assert!(saved.filters.contains_key("D:/one"));
            assert_eq!(saved.panel_widths["history"], 640);
        }
    }

    #[test]
    fn set_preferences_keeps_the_look() {
        let temp = Temp::new();
        let look = Look { theme: Theme::Dark, native_frame: true, size_bars: false };
        set_look(&temp.0, look.clone()).unwrap();
        let preferences = Preferences { check_for_updates: false, start_with_system: true, close_to_tray: false };
        let saved = set_preferences(&temp.0, |saved| *saved = preferences.clone()).unwrap();
        assert_eq!(saved, load(&temp.0));
        assert_eq!(saved.look, look);
        assert_eq!(saved.preferences, preferences);
    }
}
