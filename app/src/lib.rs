//! RustPad: a private, offline notepad built with Rust and Slint.
//!
//! The Slint UI lives in `ui/` and is compiled by `build.rs`. All state and
//! persistence live here and in `rustpad-core`; the only platform-specific
//! code is the small `android_main` entry point at the bottom of this file.

use rustpad_core::{
    detect_text_rtl, format_relative_time_for, now_millis, Language, Notebook, Strings,
};
use slint::{ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

type SharedState = Rc<RefCell<AppState>>;

/// The whole app's in-memory state. The notebook is the persisted document;
/// the editor fields mirror what the Slint text inputs currently show.
struct AppState {
    notebook: Notebook,
    path: PathBuf,
    lang: Language,
    query: String,
    editor_open: bool,
    /// `0` means no persisted note yet (a new empty draft or the editor is closed).
    current_id: u64,
    editor_title: String,
    editor_body: String,
    dirty: bool,
    selection_mode: bool,
    selected: HashSet<u64>,
}

/// Pick the UI language from the Android configuration when available, then
/// fall back to the OS locale. The app follows the phone language; older
/// versions stored an override in notes.json, which is deliberately ignored.
fn detect_language(android_locale: Option<String>) -> Language {
    let tag = android_locale
        .filter(|tag| !tag.trim().is_empty())
        .or_else(sys_locale::get_locale);
    tag.map(|tag| Language::from_locale(&tag))
        .unwrap_or(Language::En)
}

impl AppState {
    fn new(path: PathBuf, android_locale: Option<String>) -> Self {
        let notebook = Notebook::load_or_default(&path);
        let lang = detect_language(android_locale);
        Self {
            notebook,
            path,
            lang,
            query: String::new(),
            editor_open: false,
            current_id: 0,
            editor_title: String::new(),
            editor_body: String::new(),
            dirty: false,
            selection_mode: false,
            selected: HashSet::new(),
        }
    }

    /// Write pending changes to disk. Returns `true` when nothing is dirty or
    /// the atomic save succeeded.
    fn flush(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        match self.notebook.save(&self.path) {
            Ok(()) => {
                self.dirty = false;
                true
            }
            Err(err) => {
                eprintln!("RustPad: could not save {}: {err}", self.path.display());
                false
            }
        }
    }

    /// Reflect an edit in the notebook. A new draft is only materialised once
    /// it has content; clearing an existing note removes it again.
    fn commit_editor(&mut self, now_ms: u64) {
        let empty =
            self.editor_title.trim().is_empty() && self.editor_body.trim().is_empty();

        if self.current_id == 0 {
            if !empty {
                self.current_id = self.notebook.create_note(
                    self.editor_title.clone(),
                    self.editor_body.clone(),
                    now_ms,
                );
                self.dirty = true;
            }
        } else if empty {
            self.notebook.delete_note(self.current_id);
            self.current_id = 0;
            self.dirty = true;
        } else if self.notebook.update_note(
            self.current_id,
            self.editor_title.clone(),
            self.editor_body.clone(),
            now_ms,
        ) {
            self.dirty = true;
        }
    }
}

fn status_text(lang: Language, saved: bool, editor_open: bool, current_id: u64) -> &'static str {
    let strings = lang.strings();
    if !saved {
        strings.save_failed
    } else if editor_open && current_id == 0 {
        strings.draft
    } else {
        strings.saved
    }
}

fn saving_text(lang: Language) -> &'static str {
    lang.strings().saving
}

fn field_is_rtl(text: &str, lang: Language) -> bool {
    detect_text_rtl(text).unwrap_or_else(|| lang.is_rtl())
}

/// Bundled font family that covers the UI language's script.
fn font_family(lang: Language) -> &'static str {
    match lang {
        Language::Ar | Language::Ur | Language::Fa => "Noto Sans Arabic",
        Language::Hi => "Noto Sans Devanagari",
        Language::Zh => "Noto Sans SC",
        Language::Ja => "Noto Sans JP",
        Language::Ko => "Noto Sans KR",
        Language::En
        | Language::Es
        | Language::Fr
        | Language::De
        | Language::Pt
        | Language::Ru
        | Language::Tr
        | Language::Id => "Noto Sans",
    }
}

/// Apply all localized static labels, font and layout direction flags.
fn apply_language(ui: &MainWindow, lang: Language) {
    let strings = lang.strings();
    ui.set_rtl(lang.is_rtl());
    ui.set_ui_font(font_family(lang).into());
    ui.set_header_title(strings.header_title.into());
    ui.set_search_placeholder(strings.search_placeholder.into());
    ui.set_title_placeholder(strings.title_placeholder.into());
    ui.set_body_placeholder(strings.body_placeholder.into());
    ui.set_delete_title(strings.delete_title.into());
    ui.set_delete_body(strings.delete_body.into());
    ui.set_cancel_label(strings.cancel_label.into());
    ui.set_delete_label(strings.delete_label.into());
}

/// Notes data location:
/// - Android: a folder inside the app's private internal data directory.
/// - Desktop: `RUSTPAD_DATA_DIR`, else XDG data dir, else `~/.local/share`.
fn data_file_path(android_data_dir: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = android_data_dir {
        return dir.join("rustpad").join("notes.json");
    }
    if let Ok(dir) = std::env::var("RUSTPAD_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir).join("notes.json");
        }
    }
    if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir).join("rustpad").join("notes.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("rustpad")
                .join("notes.json");
        }
    }
    std::env::temp_dir().join("rustpad").join("notes.json")
}

/// Rebuild the list model and empty state copy from the notebook and search query.
fn apply_list(ui: &MainWindow, state: &AppState) {
    let now = now_millis();
    let lang = state.lang;
    let query = state.query.trim();
    let matches = state.notebook.search(query);
    let shown = matches.len();

    let items: Vec<NoteItem> = matches
        .iter()
        .map(|note| {
            let title = note.display_title_for(lang);
            let preview = note.preview_for(lang);
            NoteItem {
                id: note.id as i32,
                title_rtl: field_is_rtl(title, lang),
                preview_rtl: field_is_rtl(&preview, lang),
                selected: state.selected.contains(&note.id),
                title: title.into(),
                preview: preview.into(),
                stamp: format_relative_time_for(note.updated_at, now, lang).into(),
            }
        })
        .collect();
    ui.set_notes(ModelRc::new(VecModel::from(items)));
    ui.set_show_empty(shown == 0);
    ui.set_search_rtl(field_is_rtl(&state.query, lang));

    if shown == 0 {
        let strings = lang.strings();
        if query.is_empty() {
            ui.set_empty_title(strings.empty_no_notes_title.into());
            ui.set_empty_body(strings.empty_no_notes_body.into());
        } else {
            let shown_query: String = query.chars().take(40).collect();
            ui.set_empty_title(strings.empty_no_matches_title.into());
            ui.set_empty_body(strings.no_matches_body(&shown_query).into());
        }
    }

    apply_selection_ui(ui, state);
}

/// Reflect multi-select state in the header and FAB count.
fn apply_selection_ui(ui: &MainWindow, state: &AppState) {
    let strings = state.lang.strings();
    let count = state.selected.len();
    ui.set_selection_mode(state.selection_mode);
    ui.set_selected_count(count as i32);
    if state.selection_mode {
        if count == 0 {
            ui.set_header_title(strings.select_notes_title.into());
        } else {
            ui.set_header_title(Strings::with_count(strings.selected_count, count).into());
        }
    } else {
        ui.set_header_title(strings.header_title.into());
    }
}

/// Register the bundled Noto script fonts as fallbacks so mixed-script notes
/// render regardless of the chosen UI language (for example Arabic notes while
/// the UI is English, or Latin notes while the UI is Arabic).
fn install_font_fallbacks() {
    use slint::fontique_012::fontique;

    let mut collection = slint::fontique_012::shared_collection();
    let scripts: [([u8; 4], &[&str]); 8] = [
        (*b"Arab", &["Noto Sans Arabic"]),
        (*b"Deva", &["Noto Sans Devanagari"]),
        (*b"Latn", &["Noto Sans"]),
        (*b"Cyrl", &["Noto Sans"]),
        (*b"Hani", &["Noto Sans SC", "Noto Sans JP"]),
        (*b"Hira", &["Noto Sans JP"]),
        (*b"Kana", &["Noto Sans JP"]),
        (*b"Hang", &["Noto Sans KR"]),
    ];

    for (script, families) in scripts {
        let ids: Vec<_> = families
            .iter()
            .filter_map(|name| collection.family_id(name))
            .collect();
        if !ids.is_empty() {
            collection.append_fallbacks(
                fontique::FallbackKey::new(fontique::Script::from_bytes(script), None),
                ids.into_iter(),
            );
        }
    }
}

fn apply_editor_meta(ui: &MainWindow, state: &AppState) {
    ui.set_editing_id(state.current_id as i32);
    ui.set_editing_title_rtl(field_is_rtl(&state.editor_title, state.lang));
    ui.set_editing_body_rtl(field_is_rtl(&state.editor_body, state.lang));

    if state.dirty {
        ui.set_save_status(saving_text(state.lang).into());
        ui.set_unsaved(true);
    } else {
        ui.set_save_status(status_text(state.lang, true, state.editor_open, state.current_id).into());
        ui.set_unsaved(false);
    }
}

fn connect_callbacks(ui: &MainWindow, state: &SharedState) {
    let ui_weak = ui.as_weak();

    // ---- List screen --------------------------------------------------------

    ui.on_new_note({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.query.clear();
            st.selection_mode = false;
            st.selected.clear();
            st.editor_open = true;
            st.current_id = 0;
            st.editor_title.clear();
            st.editor_body.clear();
            let lang = st.lang;
            let dirty = st.dirty;
            let status = status_text(lang, !dirty, true, 0);
            drop(st);

            ui.set_search_text("".into());
            ui.set_search_rtl(lang.is_rtl());
            ui.set_editing_id(0);
            ui.set_editing_title("".into());
            ui.set_editing_body("".into());
            ui.set_editing_title_rtl(lang.is_rtl());
            ui.set_editing_body_rtl(lang.is_rtl());
            ui.set_save_status(status.into());
            ui.set_unsaved(dirty);
            ui.set_show_delete_confirm(false);
            ui.set_editor_open(true);
        }
    });

    ui.on_open_note({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move |id| {
            if id <= 0 {
                return;
            }
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            if st.selection_mode {
                let note_id = id as u64;
                if st.notebook.note(note_id).is_some() {
                    if !st.selected.insert(note_id) {
                        st.selected.remove(&note_id);
                    }
                    apply_list(&ui, &st);
                }
                return;
            }
            let Some(note) = st.notebook.note(id as u64).cloned() else {
                return;
            };
            st.current_id = note.id;
            st.editor_title = note.title.clone();
            st.editor_body = note.body.clone();
            st.editor_open = true;
            let lang = st.lang;
            let dirty = st.dirty;
            let status = status_text(lang, !dirty, true, note.id);
            let title_rtl = field_is_rtl(&note.title, lang);
            let body_rtl = field_is_rtl(&note.body, lang);
            drop(st);

            ui.set_editing_id(note.id as i32);
            ui.set_editing_title(note.title.into());
            ui.set_editing_body(note.body.into());
            ui.set_editing_title_rtl(title_rtl);
            ui.set_editing_body_rtl(body_rtl);
            ui.set_save_status(status.into());
            ui.set_unsaved(dirty);
            ui.set_show_delete_confirm(false);
            ui.set_editor_open(true);
        }
    });

    ui.on_search_changed({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move |text| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.query = text.to_string();
            apply_list(&ui, &st);
        }
    });

    ui.on_long_press_note({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move |id| {
            if id <= 0 {
                return;
            }
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            let note_id = id as u64;
            if st.editor_open || st.notebook.note(note_id).is_none() {
                return;
            }
            st.selection_mode = true;
            st.selected.insert(note_id);
            apply_list(&ui, &st);
        }
    });

    ui.on_toggle_selection_mode({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.selection_mode = !st.selection_mode;
            st.selected.clear();
            apply_list(&ui, &st);
        }
    });

    // ---- Editor -------------------------------------------------------------

    ui.on_title_changed({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move |text| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.editor_title = text.to_string();
            st.commit_editor(now_millis());
            apply_editor_meta(&ui, &st);
        }
    });

    ui.on_body_changed({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move |text| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.editor_body = text.to_string();
            st.commit_editor(now_millis());
            apply_editor_meta(&ui, &st);
        }
    });

    ui.on_flush_notes({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            let saved = st.flush();
            let status = status_text(st.lang, saved, st.editor_open, st.current_id);
            drop(st);
            ui.set_unsaved(!saved);
            ui.set_save_status(status.into());
        }
    });

    ui.on_close_editor({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.editor_open = false;
            st.current_id = 0;
            let saved = st.flush();
            let status = status_text(st.lang, saved, false, 0);
            apply_list(&ui, &st);
            drop(st);

            ui.set_editor_open(false);
            ui.set_show_delete_confirm(false);
            ui.set_unsaved(!saved);
            ui.set_save_status(status.into());
        }
    });

    ui.on_request_delete({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let st = state.borrow();
            if st.current_id != 0 {
                let strings = st.lang.strings();
                ui.set_delete_title(strings.delete_title.into());
                ui.set_delete_body(strings.delete_body.into());
                ui.set_show_delete_confirm(true);
            }
        }
    });

    ui.on_request_delete_selected({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let st = state.borrow();
            if !st.selection_mode || st.selected.is_empty() {
                return;
            }
            let strings = st.lang.strings();
            let count = st.selected.len();
            if count == 1 {
                ui.set_delete_title(strings.delete_title.into());
            } else {
                ui.set_delete_title(Strings::with_count(strings.delete_notes_title, count).into());
            }
            ui.set_delete_body(strings.delete_body.into());
            ui.set_show_delete_confirm(true);
        }
    });

    ui.on_cancel_delete({
        let ui_weak = ui_weak.clone();
        move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_show_delete_confirm(false);
            }
        }
    });

    ui.on_delete_confirmed({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            if !st.editor_open && st.selection_mode {
                let ids: Vec<u64> = st.selected.iter().copied().collect();
                for id in &ids {
                    st.notebook.delete_note(*id);
                }
                if !ids.is_empty() {
                    st.dirty = true;
                }
                st.selected.clear();
                st.selection_mode = false;
                let saved = st.flush();
                apply_list(&ui, &st);
                drop(st);

                ui.set_show_delete_confirm(false);
                ui.set_unsaved(!saved);
                return;
            }

            let id = st.current_id;
            if id != 0 {
                st.notebook.delete_note(id);
                st.dirty = true;
            }
            st.current_id = 0;
            st.editor_open = false;
            st.editor_title.clear();
            st.editor_body.clear();
            let lang = st.lang;
            let saved = st.flush();
            let status = status_text(lang, saved, false, 0);
            apply_list(&ui, &st);
            drop(st);

            ui.set_show_delete_confirm(false);
            ui.set_editor_open(false);
            ui.set_editing_id(0);
            ui.set_editing_title("".into());
            ui.set_editing_body("".into());
            ui.set_editing_title_rtl(lang.is_rtl());
            ui.set_editing_body_rtl(lang.is_rtl());
            ui.set_unsaved(!saved);
            ui.set_save_status(status.into());
        }
    });
}

fn run_with_state(state: SharedState) {
    let ui = MainWindow::new().expect("failed to create the RustPad window");
    install_font_fallbacks();
    connect_callbacks(&ui, &state);

    {
        let st = state.borrow();
        apply_language(&ui, st.lang);
        ui.set_editing_id(0);
        ui.set_editing_title("".into());
        ui.set_editing_body("".into());
        ui.set_editing_title_rtl(st.lang.is_rtl());
        ui.set_editing_body_rtl(st.lang.is_rtl());
        ui.set_search_text("".into());
        ui.set_editor_open(false);
        ui.set_show_delete_confirm(false);
        ui.set_unsaved(false);
        ui.set_save_status(status_text(st.lang, true, false, 0).into());
        apply_list(&ui, &st);
    }

    ui.run().expect("Slint event loop failed");
}

/// Run RustPad on the host using the default desktop data location.
pub fn run() {
    let state = Rc::new(RefCell::new(AppState::new(data_file_path(None), None)));
    run_with_state(state);
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    use slint::android::android_activity::{MainEvent, PollEvent};

    let android_locale = app.config().language();
    let data_path = data_file_path(app.internal_data_path());
    let state: SharedState = Rc::new(RefCell::new(AppState::new(data_path, android_locale)));
    let event_state = state.clone();

    let init = slint::android::init_with_event_listener(app, move |event| {
        // The debounce timer stops while the activity is in the background.
        // Flush on lifecycle boundaries so edits are already on disk if the
        // process is paused, stopped or destroyed.
        let should_flush = matches!(
            event,
            PollEvent::Main(
                MainEvent::Pause
                    | MainEvent::Stop
                    | MainEvent::Destroy
                    | MainEvent::SaveState { .. }
            )
        );
        if should_flush {
            if let Ok(mut st) = event_state.try_borrow_mut() {
                let _ = st.flush();
            }
        }
    });

    if let Err(err) = init {
        eprintln!("RustPad: failed to initialise the Slint Android backend: {err}");
        return;
    }

    run_with_state(state);
}
