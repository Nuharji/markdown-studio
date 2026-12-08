/* Quick note window (quicknote.html; Rust: quicknote.rs): one small note that is kept on disk as you type.
   The pin keeps the window above all others. "Open in Markdown Studio" copies the note into a new document of the main
   window. Colors, font and language follow the main window: app.js keeps them in localStorage (LOOK), which both
   windows share. */
(() => {
  'use strict';
  const invoke = window.__TAURI__ ? window.__TAURI__.core.invoke : null;
  const LOOK = 'markdown-studio.look';
  const T = {
    en: {title: 'Quick note', ph: 'Jot something down …\n\nSaved as you type.', pin: 'Pin: keep above all windows', unpin: 'Unpin',
      toDoc: 'Open in Markdown Studio as a new document', words: n => n === 1 ? '1 word' : `${n} words`, saved: 'Saved', saving: 'Saving …', fail: 'Not saved!'},
    de: {title: 'Schnellnotiz', ph: 'Schnell etwas notieren …\n\nWird beim Tippen gespeichert.', pin: 'Anpinnen: bleibt über allen Fenstern', unpin: 'Nicht mehr anpinnen',
      toDoc: 'In Markdown Studio als neues Dokument öffnen', words: n => n === 1 ? '1 Wort' : `${n} Wörter`, saved: 'Gespeichert', saving: 'Speichert …', fail: 'Nicht gespeichert!'}
  };
  const $ = s => document.querySelector(s);
  const note = $('#note'), pin = $('#pin');
  let L = T.en, pinned = false, saveT = null, lastSaved = '';

  function applyLook() {
    let look = null;
    try { look = JSON.parse(localStorage.getItem(LOOK)); } catch (e) {}
    const root = document.documentElement;
    if (look && look.vars) for (const [k, v] of Object.entries(look.vars)) if (v) root.style.setProperty(k, v);
    if (look && look.scheme) root.style.colorScheme = look.scheme;
    if (look && look.theme) root.dataset.theme = look.theme;
    const lang = look && T[look.lang] ? look.lang : ((navigator.language || 'en').toLowerCase().startsWith('de') ? 'de' : 'en');
    root.lang = lang; L = T[lang];
    document.title = L.title;
    $('#title').textContent = L.title;
    note.placeholder = L.ph;
    $('#toDoc').title = L.toDoc;
    showPin(); count();
  }
  function showPin() { pin.setAttribute('aria-pressed', String(pinned)); pin.title = pinned ? L.unpin : L.pin; }
  function count() { const n = (note.value.match(/\S+/g) || []).length; $('#count').textContent = L.words(n); }
  const state = s => { $('#state').textContent = s ? L[s] : ''; };

  async function saveNow() {
    clearTimeout(saveT); saveT = null;
    const text = note.value;
    if (text === lastSaved) return;
    if (!invoke) { try { localStorage.setItem('markdown-studio.quicknote', text); } catch (e) {} lastSaved = text; return state('saved'); }
    try { await invoke('quick_note_save', {text}); lastSaved = text; state(note.value === text ? 'saved' : 'saving'); }
    catch (e) { state('fail'); }
  }
  note.addEventListener('input', () => { count(); state('saving'); clearTimeout(saveT); saveT = setTimeout(saveNow, 200); });
  window.addEventListener('blur', saveNow);
  window.addEventListener('beforeunload', saveNow);
  // Tab indents instead of leaving the field.
  note.addEventListener('keydown', e => {
    if (e.key === 'Tab' && !e.ctrlKey && !e.altKey && !e.metaKey) { e.preventDefault(); document.execCommand('insertText', false, '\t'); }
  });

  pin.onclick = async () => {
    pinned = !pinned; showPin();
    if (invoke) try { await invoke('quick_note_pin', {on: pinned}); } catch (e) { pinned = !pinned; showPin(); }
  };
  $('#toDoc').onclick = async () => {
    await saveNow();
    if (invoke && note.value.trim()) invoke('quick_note_to_doc', {text: note.value}).catch(() => {});
  };
  // Ctrl/Cmd+Shift+T toggles the pin; Ctrl/Cmd+S saves at once (it saves anyway).
  window.addEventListener('keydown', e => {
    const ctrl = e.ctrlKey || e.metaKey, k = (e.key || '').toLowerCase();
    if (ctrl && e.shiftKey && k === 't') { e.preventDefault(); pin.click(); }
    else if (ctrl && !e.shiftKey && k === 's') { e.preventDefault(); saveNow(); }
  });

  // The main window changed its theme or language.
  window.addEventListener('storage', e => { if (e.key === LOOK) applyLook(); });
  window.addEventListener('focus', applyLook);

  (async () => {
    applyLook();
    let data = {text: '', pinned: false};
    if (invoke) { try { data = await invoke('quick_note_get'); } catch (e) {} }
    else { try { data.text = localStorage.getItem('markdown-studio.quicknote') || ''; } catch (e) {} }
    note.value = lastSaved = data.text || '';
    pinned = !!data.pinned; showPin(); count();
    note.focus();
    note.setSelectionRange(note.value.length, note.value.length);
  })();
})();
