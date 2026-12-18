//! Pure note logic and on-device persistence for RustPad.
//!
//! This crate deliberately has no Slint or Android dependencies: the UI crate
//! consumes it through a normal Rust dependency, and everything here is tested
//! with plain `cargo test` on the host.

use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// UI language supported by RustPad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ar,
}

impl Language {
    /// Detect a supported language from a BCP 47 locale tag (e.g. `"ar-SA"`, `"ar_EG"`).
    pub fn from_locale(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        if lower == "ar" || lower.starts_with("ar-") || lower.starts_with("ar_") {
            Self::Ar
        } else {
            Self::En
        }
    }

    /// Flip between English and Arabic.
    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Ar,
            Self::Ar => Self::En,
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Ar)
    }
}

/// Returns `true` if `ch` is a right-to-left Arabic or Hebrew script character.
fn is_rtl_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0590..=0x05FF   // Hebrew
            | 0x0600..=0x06FF // Arabic
            | 0x0750..=0x077F // Arabic Supplement
            | 0x0870..=0x08FF // Arabic Extended-B / Extended-A
            | 0xFB50..=0xFDFF // Arabic Presentation Forms-A
            | 0xFE70..=0xFEFF // Arabic Presentation Forms-B
    )
}

/// Returns `true` if `text` contains any Arabic/RTL script character.
pub fn contains_arabic(text: &str) -> bool {
    text.chars().any(is_rtl_char)
}

/// Inspect the first strong directional character in `text`:
/// `Some(true)` for RTL (Arabic/Hebrew), `Some(false)` for LTR letters,
/// or `None` when empty / punctuation / digits only.
pub fn detect_text_rtl(text: &str) -> Option<bool> {
    for ch in text.chars() {
        if is_rtl_char(ch) {
            return Some(true);
        }
        if ch.is_alphabetic() {
            return Some(false);
        }
    }
    None
}

/// A single plain-text note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
    /// Milliseconds since the Unix epoch.
    pub created_at: u64,
    /// Milliseconds since the Unix epoch.
    pub updated_at: u64,
}

impl Note {
    /// Title to show in lists and previews. Empty titles get a friendly label.
    pub fn display_title(&self) -> &str {
        self.display_title_for(Language::En)
    }

    pub fn display_title_for(&self, lang: Language) -> &str {
        let trimmed = self.title.trim();
        if trimmed.is_empty() {
            match lang {
                Language::En => "Untitled note",
                Language::Ar => "ملاحظة بدون عنوان",
            }
        } else {
            trimmed
        }
    }

    /// One-line body preview with whitespace collapsed and a sensible cap.
    pub fn preview(&self) -> String {
        self.preview_for(Language::En)
    }

    pub fn preview_for(&self, lang: Language) -> String {
        let collapsed = self.body.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            match lang {
                Language::En => "No additional text".to_string(),
                Language::Ar => "لا يوجد نص إضافي".to_string(),
            }
        } else {
            ellipsize(&collapsed, 120)
        }
    }
}

const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const MONTHS_AR: [&str; 12] = [
    "يناير",
    "فبراير",
    "مارس",
    "أبريل",
    "مايو",
    "يونيو",
    "يوليو",
    "أغسطس",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];

const DAY_MS: u64 = 86_400_000;

/// The notebook is the whole persisted document: a list of notes, the next
/// id to hand out, and an optional user-selected UI language override.
/// Ids are never reused, even after deletion.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Notebook {
    #[serde(default)]
    notes: Vec<Note>,
    #[serde(default)]
    next_id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<Language>,
}

impl Notebook {
    /// Load a notebook from disk. A missing file is an empty notebook. Invalid
    /// JSON or I/O failures are returned as errors for the caller to handle.
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => {
                let mut notebook: Self = serde_json::from_slice(&bytes)
                    .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
                notebook.normalize();
                Ok(notebook)
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err),
        }
    }

    /// Load for the app: any corruption is set aside as `*.corrupt.json` so a
    /// later save cannot silently overwrite recoverable data, and the app opens
    /// with an empty notebook instead of crashing.
    pub fn load_or_default(path: &Path) -> Self {
        match Self::load(path) {
            Ok(notebook) => notebook,
            Err(err) if err.kind() == io::ErrorKind::InvalidData => {
                let mut backup = path.with_extension("corrupt.json");
                if backup.exists() {
                    backup = path.with_extension(format!("corrupt.{}.json", now_millis()));
                }
                let _ = fs::rename(path, backup);
                Self::default()
            }
            Err(_) => Self::default(),
        }
    }

    /// Persist atomically: write a temporary file in the same directory, flush
    /// it, then rename over the destination.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let mut document = self.clone();
        document.normalize();
        let json = serde_json::to_vec_pretty(&document)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        let tmp = path.with_extension("json.tmp");
        {
            let mut file = File::create(&tmp)?;
            file.write_all(&json)?;
            file.sync_all()?;
        }
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    pub fn language(&self) -> Option<Language> {
        self.language
    }

    pub fn set_language(&mut self, lang: Language) {
        self.language = Some(lang);
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    pub fn note(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    /// Create and append a note, returning its fresh id.
    pub fn create_note(
        &mut self,
        title: impl Into<String>,
        body: impl Into<String>,
        now_ms: u64,
    ) -> u64 {
        self.normalize();
        let id = self.next_id;
        self.next_id = id.saturating_add(1).max(1);
        self.notes.push(Note {
            id,
            title: title.into(),
            body: body.into(),
            created_at: now_ms,
            updated_at: now_ms,
        });
        id
    }

    /// Update an existing note. Returns `false` if the id is unknown.
    pub fn update_note(
        &mut self,
        id: u64,
        title: impl Into<String>,
        body: impl Into<String>,
        now_ms: u64,
    ) -> bool {
        if let Some(note) = self.notes.iter_mut().find(|note| note.id == id) {
            note.title = title.into();
            note.body = body.into();
            note.updated_at = now_ms;
            true
        } else {
            false
        }
    }

    /// Remove a note, returning it if it existed.
    pub fn delete_note(&mut self, id: u64) -> Option<Note> {
        let index = self.notes.iter().position(|note| note.id == id)?;
        Some(self.notes.remove(index))
    }

    /// Case-insensitive search over title and body, newest edits first.
    pub fn search(&self, query: &str) -> Vec<&Note> {
        let needle = query.trim().to_lowercase();
        let mut matches: Vec<&Note> = self
            .notes
            .iter()
            .filter(|note| {
                needle.is_empty()
                    || note.title.to_lowercase().contains(&needle)
                    || note.body.to_lowercase().contains(&needle)
            })
            .collect();
        matches.sort_by(|a, b| {
            b.updated_at
                .cmp(&a.updated_at)
                .then_with(|| b.id.cmp(&a.id))
        });
        matches
    }

    fn normalize(&mut self) {
        let highest = self.notes.iter().map(|note| note.id).max().unwrap_or(0);
        self.next_id = self
            .next_id
            .max(highest.saturating_add(1))
            .max(1);
    }
}

/// Current wall-clock time in milliseconds since the Unix epoch.
pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Human-friendly label such as "0 words" or "1 word".
pub fn word_count_label(text: &str) -> String {
    let count = text.split_whitespace().count();
    if count == 1 {
        "1 word".to_string()
    } else {
        format!("{count} words")
    }
}

/// Short relative timestamp for the note list.
pub fn format_relative_time(updated_at_ms: u64, now_ms: u64) -> String {
    format_relative_time_for(updated_at_ms, now_ms, Language::En)
}

/// Short relative timestamp localized for English or Arabic.
pub fn format_relative_time_for(updated_at_ms: u64, now_ms: u64, lang: Language) -> String {
    let elapsed_secs = now_ms.saturating_sub(updated_at_ms) / 1000;

    match lang {
        Language::En => {
            if elapsed_secs < 45 {
                return "Just now".to_string();
            }
            if elapsed_secs < 3_600 {
                return format!("{}m ago", (elapsed_secs / 60).max(1));
            }
            if elapsed_secs < 86_400 {
                return format!("{}h ago", elapsed_secs / 3_600);
            }
            if elapsed_secs < 7 * 86_400 {
                return format!("{}d ago", elapsed_secs / 86_400);
            }

            let updated = civil_from_days((updated_at_ms / DAY_MS) as i64);
            let today = civil_from_days((now_ms / DAY_MS) as i64);
            let month = MONTHS_EN[(updated.1 - 1) as usize];
            if updated.0 == today.0 {
                format!("{month} {}", updated.2)
            } else {
                format!("{month} {}, {}", updated.2, updated.0)
            }
        }
        Language::Ar => {
            if elapsed_secs < 45 {
                return "الآن".to_string();
            }
            if elapsed_secs < 3_600 {
                return format!("منذ {} د", (elapsed_secs / 60).max(1));
            }
            if elapsed_secs < 86_400 {
                return format!("منذ {} س", elapsed_secs / 3_600);
            }
            if elapsed_secs < 7 * 86_400 {
                return format!("منذ {} ي", elapsed_secs / 86_400);
            }

            let updated = civil_from_days((updated_at_ms / DAY_MS) as i64);
            let today = civil_from_days((now_ms / DAY_MS) as i64);
            let month = MONTHS_AR[(updated.1 - 1) as usize];
            if updated.0 == today.0 {
                format!("{} {month}", updated.2)
            } else {
                format!("{} {month} {}", updated.2, updated.0)
            }
        }
    }
}

fn ellipsize(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut shortened: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        shortened.push('…');
        shortened
    }
}

/// Convert days since 1970-01-01 to a proleptic Gregorian (year, month, day).
/// Based on Howard Hinnant's `civil_from_days` algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_titles_and_previews_are_friendly() {
        let note = Note {
            id: 1,
            title: "   ".to_string(),
            body: "  \n\t ".to_string(),
            created_at: 0,
            updated_at: 0,
        };
        assert_eq!(note.display_title(), "Untitled note");
        assert_eq!(note.preview(), "No additional text");
    }

    #[test]
    fn preview_collapses_whitespace_and_caps_length() {
        let note = Note {
            id: 1,
            title: "Long".to_string(),
            body: format!("  one\n\n two\tthree  {}  ", "word ".repeat(60)),
            created_at: 0,
            updated_at: 0,
        };
        let preview = note.preview();
        assert!(preview.starts_with("one two three word"));
        assert!(!preview.contains('\n'));
        assert!(preview.chars().count() <= 120);
        assert!(preview.ends_with('…'));
    }

    #[test]
    fn note_lifecycle_and_reload() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("notes.json");

        let mut notebook = Notebook::default();
        let first = notebook.create_note("Ideas", "First thought", 1_000);
        let second = notebook.create_note("", "", 2_000);
        assert_eq!((first, second), (1, 2));

        assert!(notebook.update_note(first, "Ideas", "Revised thought", 3_000));
        assert!(!notebook.update_note(999, "Nope", "Nope", 4_000));
        notebook.delete_note(second);
        notebook.save(&path).unwrap();

        let reloaded = Notebook::load(&path).unwrap();
        assert_eq!(reloaded.len(), 1);
        let note = reloaded.note(first).unwrap();
        assert_eq!(note.title, "Ideas");
        assert_eq!(note.body, "Revised thought");
        assert_eq!(note.created_at, 1_000);
        assert_eq!(note.updated_at, 3_000);
    }

    #[test]
    fn ids_are_never_reused_after_delete() {
        let mut notebook = Notebook::default();
        let first = notebook.create_note("One", "", 1);
        let second = notebook.create_note("Two", "", 2);
        notebook.delete_note(first);
        notebook.delete_note(second);
        assert_eq!(notebook.create_note("Three", "", 3), 3);
    }

    #[test]
    fn missing_file_loads_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        let notebook = Notebook::load(&dir.path().join("missing.json")).unwrap();
        assert!(notebook.is_empty());
    }

    #[test]
    fn corrupt_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.json");
        fs::write(&path, b"{ not valid json").unwrap();

        assert!(Notebook::load(&path).is_err());
        let notebook = Notebook::load_or_default(&path);
        assert!(notebook.is_empty());
        assert!(!path.exists());
        assert!(dir.path().join("notes.corrupt.json").exists());
    }

    #[test]
    fn search_is_case_insensitive_and_newest_first() {
        let mut notebook = Notebook::default();
        let a = notebook.create_note("Groceries", "Milk and bread", 100);
        let b = notebook.create_note("Weekend", "Buy MILK", 300);
        let c = notebook.create_note("Work", "Finish the report", 200);

        let results = notebook.search("milk");
        assert_eq!(
            results.iter().map(|note| note.id).collect::<Vec<_>>(),
            vec![b, a]
        );

        let results = notebook.search("  REPORT ");
        assert_eq!(results.iter().map(|note| note.id).collect::<Vec<_>>(), vec![c]);

        let all = notebook.search("");
        assert_eq!(
            all.iter().map(|note| note.id).collect::<Vec<_>>(),
            vec![b, c, a]
        );
    }

    #[test]
    fn relative_times_read_naturally() {
        let now = 10 * DAY_MS + 5_000;
        assert_eq!(format_relative_time(now - 10_000, now), "Just now");
        assert_eq!(format_relative_time(now - 5 * 60_000, now), "5m ago");
        assert_eq!(format_relative_time(now - 2 * 3_600_000, now), "2h ago");
        assert_eq!(format_relative_time(now - 3 * DAY_MS, now), "3d ago");
        // 10 days before `now` (1970-01-01) is in the same year.
        assert_eq!(format_relative_time(0, now), "Jan 1");
        // A different year includes the year for clarity.
        assert_eq!(format_relative_time(0, 400 * DAY_MS), "Jan 1, 1970");
    }

    #[test]
    fn word_count_labels_handle_singular_and_plural() {
        assert_eq!(word_count_label(""), "0 words");
        assert_eq!(word_count_label("  hello  "), "1 word");
        assert_eq!(word_count_label("hello brave new world"), "4 words");
    }

    #[test]
    fn language_locale_detection_and_toggle() {
        assert_eq!(Language::from_locale("ar"), Language::Ar);
        assert_eq!(Language::from_locale("ar-SA"), Language::Ar);
        assert_eq!(Language::from_locale("ar_EG"), Language::Ar);
        assert_eq!(Language::from_locale(" AR-MA "), Language::Ar);
        assert_eq!(Language::from_locale("en-US"), Language::En);
        assert_eq!(Language::from_locale(""), Language::En);
        assert_eq!(Language::En.toggle(), Language::Ar);
        assert_eq!(Language::Ar.toggle(), Language::En);
        assert!(Language::Ar.is_rtl());
        assert!(!Language::En.is_rtl());
    }

    #[test]
    fn text_direction_detection() {
        assert_eq!(detect_text_rtl("مرحبا بالعالم"), Some(true));
        assert_eq!(detect_text_rtl("123 قائمة التسوق"), Some(true));
        assert_eq!(detect_text_rtl("Hello مرحبا"), Some(false));
        assert_eq!(detect_text_rtl("English note"), Some(false));
        assert_eq!(detect_text_rtl("12345 !!!"), None);
        assert_eq!(detect_text_rtl("   "), None);
        assert!(contains_arabic("Note عن Rust"));
        assert!(!contains_arabic("Plain English"));
    }

    #[test]
    fn arabic_labels_and_timestamps() {
        let note = Note {
            id: 1,
            title: "".to_string(),
            body: "   ".to_string(),
            created_at: 0,
            updated_at: 0,
        };
        assert_eq!(note.display_title_for(Language::Ar), "ملاحظة بدون عنوان");
        assert_eq!(note.preview_for(Language::Ar), "لا يوجد نص إضافي");

        let now = 10 * DAY_MS + 5_000;
        assert_eq!(format_relative_time_for(now - 10_000, now, Language::Ar), "الآن");
        assert_eq!(format_relative_time_for(now - 5 * 60_000, now, Language::Ar), "منذ 5 د");
        assert_eq!(format_relative_time_for(now - 2 * 3_600_000, now, Language::Ar), "منذ 2 س");
        assert_eq!(format_relative_time_for(now - 3 * DAY_MS, now, Language::Ar), "منذ 3 ي");
        assert_eq!(format_relative_time_for(0, now, Language::Ar), "1 يناير");
        assert_eq!(format_relative_time_for(0, 400 * DAY_MS, Language::Ar), "1 يناير 1970");
    }

    #[test]
    fn language_persists_and_old_json_loads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.json");

        // Old format without `language` field still loads cleanly.
        fs::write(&path, r#"{"notes":[],"next_id":1}"#).unwrap();
        let mut nb = Notebook::load(&path).unwrap();
        assert_eq!(nb.language(), None);

        nb.set_language(Language::Ar);
        nb.save(&path).unwrap();
        let reloaded = Notebook::load(&path).unwrap();
        assert_eq!(reloaded.language(), Some(Language::Ar));
    }
}
