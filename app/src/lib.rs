//! RustPad: a private, offline notepad built with Rust and Slint.
//!
//! The Slint UI lives in `ui/` and is compiled by `build.rs`. All state and
//! persistence live here and in `rustpad-core`; the only platform-specific
//! code is the small `android_main` entry point at the bottom of this file.

use rustpad_core::{
    detect_text_rtl, format_relative_time_for, now_millis, Language, Notebook,
};
use slint::{ModelRc, VecModel};
use std::cell::RefCell;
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
}

impl AppState {
    fn new(path: PathBuf) -> Self {
        let notebook = Notebook::load_or_default(&path);
        let lang = notebook.language().unwrap_or_else(|| {
            sys_locale::get_locale()
                .map(|tag| Language::from_locale(&tag))
                .unwrap_or(Language::En)
        });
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
    match lang {
        Language::En => {
            if !saved {
                "Couldn't save — retrying"
            } else if editor_open && current_id == 0 {
                "Draft"
            } else {
                "Saved"
            }
        }
        Language::Ar => {
            if !saved {
                "تعذّر الحفظ — إعادة المحاولة"
            } else if editor_open && current_id == 0 {
                "مسودة"
            } else {
                "تم الحفظ"
            }
        }
    }
}

fn saving_text(lang: Language) -> &'static str {
    match lang {
        Language::En => "Saving…",
        Language::Ar => "جارٍ الحفظ…",
    }
}

fn field_is_rtl(text: &str, lang: Language) -> bool {
    detect_text_rtl(text).unwrap_or_else(|| lang.is_rtl())
}

/// Apply all localized static labels and layout direction flags.
fn apply_language(ui: &MainWindow, lang: Language) {
    ui.set_rtl(lang.is_rtl());
    match lang {
        Language::En => {
            ui.set_header_title("Notes".into());
            ui.set_lang_toggle_label("ع".into());
            ui.set_search_placeholder("Search".into());
            ui.set_title_placeholder("Title".into());
            ui.set_body_placeholder("Write…".into());
            ui.set_delete_title("Delete note?".into());
            ui.set_delete_body("This can't be undone.".into());
            ui.set_cancel_label("Cancel".into());
            ui.set_delete_label("Delete".into());
        }
        Language::Ar => {
            ui.set_header_title("ملاحظات".into());
            ui.set_lang_toggle_label("EN".into());
            ui.set_search_placeholder("بحث".into());
            ui.set_title_placeholder("العنوان".into());
            ui.set_body_placeholder("اكتب…".into());
            ui.set_delete_title("حذف الملاحظة؟".into());
            ui.set_delete_body("لا يمكن التراجع عن هذا الإجراء.".into());
            ui.set_cancel_label("إلغاء".into());
            ui.set_delete_label("حذف".into());
        }
    }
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
        match (lang, query.is_empty()) {
            (Language::En, true) => {
                ui.set_empty_title("No notes".into());
                ui.set_empty_body("Tap + to start writing.".into());
            }
            (Language::Ar, true) => {
                ui.set_empty_title("لا توجد ملاحظات".into());
                ui.set_empty_body("اضغط على + للبدء بالكتابة.".into());
            }
            (Language::En, false) => {
                let shown_query: String = query.chars().take(40).collect();
                ui.set_empty_title("No matches".into());
                ui.set_empty_body(format!("Nothing matches \"{shown_query}\".").into());
            }
            (Language::Ar, false) => {
                let shown_query: String = query.chars().take(40).collect();
                ui.set_empty_title("لا توجد نتائج".into());
                ui.set_empty_body(format!("لا توجد ملاحظات تطابق \"{shown_query}\".").into());
            }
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

    // ---- Language toggle ----------------------------------------------------

    ui.on_toggle_language({
        let state = state.clone();
        let ui_weak = ui_weak.clone();
        move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();
            st.lang = st.lang.toggle();
            st.notebook.set_language(st.lang);
            st.dirty = true;
            let saved = st.flush();
            let lang = st.lang;
            let status = status_text(lang, saved, st.editor_open, st.current_id);
            let title_rtl = field_is_rtl(&st.editor_title, lang);
            let body_rtl = field_is_rtl(&st.editor_body, lang);
            apply_language(&ui, lang);
            apply_list(&ui, &st);
            drop(st);

            ui.set_editing_title_rtl(title_rtl);
            ui.set_editing_body_rtl(body_rtl);
            ui.set_unsaved(!saved);
            ui.set_save_status(status.into());
        }
    });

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
            if state.borrow().current_id != 0 {
                ui.set_show_delete_confirm(true);
            }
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
    let state = Rc::new(RefCell::new(AppState::new(data_file_path(None))));
    run_with_state(state);
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    use slint::android::android_activity::{MainEvent, PollEvent};

    let data_path = data_file_path(app.internal_data_path());
    let state: SharedState = Rc::new(RefCell::new(AppState::new(data_path)));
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
