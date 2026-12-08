//! Quick note: a small floating window (ui/quicknote.html) for jotting things down. It can be pinned — then it stays
//! above all other windows (and on every desktop / Space) until it is unpinned. Its text, the pin and where the window
//! was are kept in <app data dir>/quicknote.json, so the note is still there after a restart.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

pub const LABEL: &str = "quicknote";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Note {
    pub text: String,
    pub pinned: bool,
    /// Last place and size of the window (logical pixels).
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub w: Option<f64>,
    pub h: Option<f64>,
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("quicknote.json"))
}

pub fn read(app: &AppHandle) -> Note {
    file(app).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn store(app: &AppHandle, note: &Note) -> Result<(), String> {
    let path = file(app).ok_or("no data folder")?;
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    let json = serde_json::to_string_pretty(note).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("{}: {e}", path.display()))
}

fn update(app: &AppHandle, f: impl FnOnce(&mut Note)) -> Result<(), String> {
    let mut note = read(app);
    f(&mut note);
    store(app, &note)
}

/// Keeps the window above all others (and on every desktop) or lets it be a normal window again.
fn apply_pin(win: &WebviewWindow, on: bool) {
    let _ = win.set_always_on_top(on);
    let _ = win.set_visible_on_all_workspaces(on);
}

/// Remembers where the window is, so it opens there next time.
fn remember_place(win: &tauri::Window) {
    let scale = win.scale_factor().unwrap_or(1.0);
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.inner_size()) else { return };
    let (pos, size) = (pos.to_logical::<f64>(scale), size.to_logical::<f64>(scale));
    let _ = update(win.app_handle(), |n| { n.x = Some(pos.x); n.y = Some(pos.y); n.w = Some(size.width); n.h = Some(size.height); });
}

/// Opens the quick note window — or brings it to the front when it is open already.
#[tauri::command]
pub async fn quick_note_open(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(LABEL) {
        let _ = win.unminimize();
        let _ = win.show();
        return win.set_focus().map_err(|e| e.to_string());
    }
    let note = read(&app);
    let mut b = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("quicknote.html".into()))
        .title("Quick note")
        .inner_size(note.w.unwrap_or(360.0).max(240.0), note.h.unwrap_or(420.0).max(180.0))
        .min_inner_size(240.0, 180.0)
        .always_on_top(note.pinned)
        .visible_on_all_workspaces(note.pinned)
        .disable_drag_drop_handler();
    b = match (note.x, note.y) { (Some(x), Some(y)) => b.position(x, y), _ => b.center() };
    let win = b.build().map_err(|e| e.to_string())?;
    let w = win.as_ref().window();
    win.on_window_event(move |ev| if matches!(ev, WindowEvent::CloseRequested { .. }) { remember_place(&w) });
    let _ = win.set_focus();
    Ok(())
}

/// The note's text and whether it is pinned.
#[tauri::command]
pub fn quick_note_get(app: AppHandle) -> Note {
    read(&app)
}

#[tauri::command]
pub fn quick_note_save(app: AppHandle, text: String) -> Result<(), String> {
    update(&app, |n| n.text = text)
}

/// Pins the window (always on top) or unpins it; the choice is kept for next time.
#[tauri::command]
pub fn quick_note_pin(app: AppHandle, on: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(LABEL) { apply_pin(&win, on); }
    update(&app, |n| n.pinned = on)
}

/// Hands the note to the main window, which opens it as a new document.
#[tauri::command]
pub fn quick_note_to_doc(app: AppHandle, text: String) -> Result<(), String> {
    let main = app.get_webview_window("main").ok_or("no main window")?;
    main.emit_to("main", "quick-note-doc", text).map_err(|e| e.to_string())?;
    let _ = main.unminimize();
    let _ = main.show();
    main.set_focus().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn note_json() {
        // Old or partial files still load; missing fields take their defaults.
        let n: Note = serde_json::from_str(r#"{"text":"Milch\n- Brot"}"#).unwrap();
        assert_eq!(n, Note { text: "Milch\n- Brot".into(), ..Default::default() });
        let full = Note { text: "a".into(), pinned: true, x: Some(10.0), y: Some(20.0), w: Some(300.0), h: Some(200.0) };
        assert_eq!(serde_json::from_str::<Note>(&serde_json::to_string(&full).unwrap()).unwrap(), full);
    }
}
