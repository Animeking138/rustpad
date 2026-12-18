//! RustPad: a private, offline notepad built with Rust and Slint.
//!
//! The Slint UI lives in `ui/` and is compiled by `build.rs`. All state and
//! persistence live here and in `rustpad-core`; the only platform-specific
//! code is the small `android_main` entry point at the bottom of this file.

use rustpad_core::{format_relative_time, now_millis, word_count_label, Notebook};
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
        Self {
            notebook: Notebook::load_or_default(&path),
            path,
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

fn status_text(saved: bool, editor_open: bool, current_id: u64) -> &'static str {
    if !saved {
        "Couldn't save — retrying"
    } else if editor_open && current_id == 0 {
        "Draft"
    } else {
        "Saved"
    }
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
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

/// Rebuild the list model and its surrounding labels from the notebook and
/// current search query.
fn apply_list(ui: &MainWindow, state: &AppState) {
    let now = now_millis();
    let total = state.notebook.len();
    let query = state.query.trim();
    let matches = state.notebook.search(query);
    let shown = matches.len();

    let items: Vec<NoteItem> = matches
        .iter()
        .map(|note| NoteItem {
            id: note.id as i32,
            title: note.display_title().into(),
            preview: note.preview().into(),
            stamp: format_relative_time(note.updated_at, now).into(),
        })
        .collect();
    ui.set_notes(ModelRc::new(VecModel::from(items)));
    ui.set_show_empty(shown == 0);

    let summary = if total == 0 {
        "Everything stays on this device".to_string()
    } else if query.is_empty() {
        format!("{} · saved offline", count_label(total, "note", "notes"))
    } else {
        format!("{shown} of {}", count_label(total, "note", "notes"))
    };
    ui.set_list_summary(summary.into());

    if shown == 0 {
        if query.is_empty() {
            ui.set_empty_title("No notes yet".into());
            ui.set_empty_body("Tap the + button to capture your first thought.".into());
        } else {
            let shown_query: String = query.chars().take(40).collect();
            ui.set_empty_title("Nothing found".into());
            ui.set_empty_body(
                format!("No notes match \"{shown_query}\". Try a different word.").into(),
            );
        }
    }
}

fn apply_editor_meta(ui: &MainWindow, state: &AppState) {
    let words = state.editor_body.split_whitespace().count();
    ui.set_editing_id(state.current_id as i32);
    ui.set_word_count_label(count_label(words, "word", "words").into());

    if state.dirty {
        ui.set_save_status("Saving…".into());
        ui.set_unsaved(true);
    } else {
        ui.set_save_status(if state.current_id == 0 { "Draft" } else { "Saved" }.into());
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
            st.editor_open = true;
            st.current_id = 0;
            st.editor_title.clear();
            st.editor_body.clear();
            drop(st);

            ui.set_search_text("".into());
            ui.set_editing_id(0);
            ui.set_editing_title("".into());
            ui.set_editing_body("".into());
            ui.set_word_count_label("0 words".into());
            ui.set_save_status("New note".into());
            ui.set_unsaved(false);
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

            let words = word_count_label(&note.body);
            drop(st);

            ui.set_editing_id(note.id as i32);
            ui.set_editing_title(note.title.into());
            ui.set_editing_body(note.body.into());
            ui.set_word_count_label(words.into());
            ui.set_save_status("Saved".into());
            ui.set_unsaved(false);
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
            let status = status_text(saved, st.editor_open, st.current_id);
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
            let status = status_text(saved, false, 0);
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
            let saved = st.flush();
            let status = status_text(saved, false, 0);
            apply_list(&ui, &st);
            drop(st);

            ui.set_show_delete_confirm(false);
            ui.set_editor_open(false);
            ui.set_editing_id(0);
            ui.set_editing_title("".into());
            ui.set_editing_body("".into());
            ui.set_word_count_label("0 words".into());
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
        ui.set_editing_id(0);
        ui.set_editing_title("".into());
        ui.set_editing_body("".into());
        ui.set_search_text("".into());
        ui.set_editor_open(false);
        ui.set_show_delete_confirm(false);
        ui.set_unsaved(false);
        ui.set_save_status("Saved".into());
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
