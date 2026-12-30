# Changelog

## 1.28.0 — 2026-12-30
- Knowunity design: **its own app icon with Pavi**, the new mascot of the Studio AI (a round blue glow ball with big eyes,
  a waving arm and a star on its antenna) on the lilac tile, with the app's letters as a white badge — in the Dock /
  taskbar; in the window Pavi peeks out of the big logo tile (applogo.js, the same in every app).
- The AI is called **Pavi** everywhere: "Send to Agent Studio" now asks for a task for Pavi (agentlink.js).

## 1.27.0 — 2026-12-12
- New: **the layouts are now really built differently**, not just other corners: **Modern** has one bar for menu and
  options and the tools as a dock below the work area; **CLI** puts the menu as a status line at the bottom (like tmux)
  and starts the options bar with a prompt; **Focus** has one slim bar and the tool rail waits at the left edge until you
  point at it; **Mirrored** has the options bar below the work area; **Proton** shows the menus as a list in a sidebar on
  the left, with the big action button on top. **Custom** combines all of it (menu bar top / bottom / sidebar / pill, one
  or two bars, options bar top / bottom, tool rail left / right / bottom / floating, corners „Pill“). The previews in the
  layout picker show the new structure.
- New: **Knowunity** theme and layout, in the style of the Knowunity app: dark night blue with its lilac accent (dark
  letters on lilac), pill buttons standing on a ledge, the menus as a floating pill tab bar at the bottom, the work area
  and panels as big rounded cards, heavy headings. The app logo follows the theme.

## 1.26.0 — 2026-12-08
- New: **Quick Note** — a small floating window for jotting things down. File → **Quick Note** (Ctrl+Shift+N / Cmd+Shift+N) opens it, or brings it to the front. The pin button (or Ctrl+Shift+T in the window) pins it: it then stays above all other windows — on every desktop / Space too — until you unpin it. The note is saved as you type and is still there after a restart, together with the pin and the window's place and size. "Open in Markdown Studio" (the arrow button) turns the note into a new document. The window follows the app's theme and language. Closing the main window closes the quick note too.
- Fixed: a choice in a right-click menu only reaches the window it was opened in.

## 1.25.0 — 2026-12-08
- New: picture size in the link, Obsidian style — `![Transformer|250](<Screenshot.png>)` shows the picture 250 px wide (height follows), `![Transformer|250x100](bild.png)` sets width and height. The size is not part of the alt text. Works in the preview, the HTML export and the Word export.

## 1.24.0 — 2026-11-29
- New: the font **Progressive Punctuation** (progressivepunctuation.com) comes with the app — 14 extra punctuation marks for tone: irony mark, sarcasm mark, snark mark, interrobang, rhetorical question, question comma, exclamation comma, acclamation, certitude, doubt, authority, love point, friendly period and El Rey. Insert → **Progressive Punctuation…** (Ctrl+Shift+P, or the tool rail) shows them all; a click inserts the mark. They show in the editor, the preview, the HTML export (the font is embedded) and the Word export. On every start the app installs the font for you if it is missing (macOS: ~/Library/Fonts, Windows: your user fonts, Linux: ~/.local/share/fonts), so Word, Pages or LibreOffice show the marks too. A font file of that name that is already there is never overwritten.
- Fixed: with many open tabs the right panel / dock no longer gets pushed out of the window (layouts with the panels beside the work area, e.g. Focus, Proton, Custom).

## 1.23.0 — 2026-11-25
- New: pictures from your computer. Insert → **Image from File…** (Ctrl+Shift+I, the tool rail or right-click in the editor) lets you choose one or more pictures (PNG, JPEG, GIF, WebP, SVG, BMP, ICO, AVIF) and writes `![name](path)` — relative to the note (`Bilder/x.png`, `../Bilder/x.png`), or with the full path if the note isn't saved yet. The preview now shows local pictures (relative or absolute paths, `file:///` links); a missing picture gets a dashed frame with a hint. Changed a picture in another program? Back in the app it's shown afresh. The HTML export embeds local pictures, so the page works on its own; Word export already did.

## 1.22.0 — 2026-11-17
- New: theme **Proton** — dark violet-grey with a violet accent, and the app logo in the violet fade of the Proton apps (menu bar, start page, Dock / taskbar).
- New: layout **Proton** — one calm frame: menu, tool bar, rail and side panels share the frame color without lines, the panels sit on the left, the work area is a rounded sheet inside the frame; roomy, no status bar. Works with every theme.

## 1.21.0 — 2026-11-14
- New: the app logo follows the theme — the logo in the menu bar, the big tile on the start page and, while the app runs, the icon in the Dock (macOS) and the taskbar / window icon (Windows, Linux). CLI themes: black with the accent color and an edge in it; High contrast: black and white with a yellow edge; Graphite: gray with the logo in the app's color; GitHub and Sand: a light card; GitHub Dark, Midnight and Dusk: tinted with the theme; Light and Rosé: the light tile. Dark keeps the usual icon.

## 1.20.0 — 2026-11-12
- New (Beta): layout **3D (Beta)** — Markdown Studio as a real **bookcase**. The open folder stands in it: one shelf per folder (with a brass name plate), one book per note, colored like the folder in the graph; without a folder the open documents and the recently opened files stand there. A click (or Tab + Enter) opens the note, a book you point at slides out, the open note sticks out a little. Drag turns the room, the wheel / pinch zooms, Shift + drag moves it, the search field finds books. "To the app" (or Esc) shows the normal window, the button "3D view" at the bottom right brings the bookcase back. Choose it in Settings → Appearance → Layout. Plain CSS 3D, follows the theme.

## 1.19.0 — 2026-11-05
- New: four more CLI themes with other accent colors — CLI Amber, CLI Cyan, CLI Magenta and CLI White (black, monospace, square, like CLI (Terminal), just not green). Choose them like the other themes (Settings → Appearance or Settings menu → Theme).

## 1.18.0 — 2026-11-05
- New: six themes — Midnight (navy, blue), Dusk (plum, violet), Graphite (neutral gray, orange), High contrast (black, white, yellow — easy to read), Sand (warm beige, terracotta) and Rosé (soft pink, raspberry).
- New: two layouts — **Focus** (roomy, no status bar, bars and panels without lines, the tool rail fades until you point at it) and **Mirrored** (panels on the left, tool rail on the right). Choose them in Settings → Appearance (the themes also in the Settings menu).

## 1.17.0 — 2026-11-05
- New: CLI theme and CLI layout. Theme "CLI (Terminal)": black, phosphor green, monospace, square corners. Layout "CLI": monospace font, compact, square and flat (no shadows) — goes with every theme. Choose them in Settings → Appearance (the theme also in the Settings menu). The layout "Custom" also gets the new option Font → Monospace.

## 1.16.0 — 2026-11-05
- New: own theme and layout for this app. Settings → Appearance → "Only for this app": the theme and layout you choose here stay with Markdown Studio; "Like Studio Hub" (default) keeps it looking like all Studio apps. Also settable in Studio Hub 1.13 → Theme per app.

## 1.15.1 — 2026-11-03
- Fix (macOS): the app no longer asks again and again for access to your Documents folder (or Desktop, Downloads). The app is now signed as a whole, so macOS can remember your answer. After an update, macOS may ask once more.

## 1.15.0 — 2026-11-03
- New: MCP server. Started with `--mcp`, Markdown Studio opens no window and lets Claude, ChatGPT and other MCP clients use it: `list_notes`, `read_note`, `write_note`, `search_notes`, `note_graph`, `render_html`. Only Markdown files are written, an existing note only with `overwrite`. Setup: see README → MCP.

## 1.14.0 — 2026-10-30
- New: Layouts, next to the themes (Settings → Appearance; shared by all Studio apps, any layout goes with any theme). **Adobe** is the look so far; **Modern** has rounded, floating panels and more room; **Custom** is yours: panels and tool rail left or right, density, corners, floating panels, status bar.

## 1.13.0 — 2026-10-29
- New: Hide folders in the graph. Right-click a folder in the sidebar → Hide in Graph: its notes (and subfolders) leave the graph of notes and the Links tab's small graph, along with notes not created yet that only they link to. They stay in the sidebar, dimmed with a crossed-out eye; click the eye, the folder's chip in the graph legend, or right-click → Show in Graph Again to bring them back (“Show All Hidden Folders” at once). Hidden folders are kept per folder you open, also across restarts, and follow when a folder is renamed or moved. The note you have open is always shown.

## 1.12.0 — 2026-10-24
- New: Send to Agent Studio (File menu, Ctrl+Shift+A, or right-click in the editor): the note or the selection with a task
  for Claude — Proofread (as a new file "… (proofread).md"), Summarize, Study sheet, Explain / check facts, or your own
  task. The answer and the new files come back as a card at the bottom right; a Markdown file opens here with one click.
  An unsaved note goes as its text. Needs Agent Studio 0.8 or later.

## 1.11.0 — 2026-10-24
- New: Open a whole folder (File → Open Folder…, Ctrl+Shift+O). A sidebar shows its subfolders and notes (folders first, “Teil 2” before “Teil 10”), the open note highlighted; filter by name; Alt+B shows or hides it. The folder is opened again at the next start; recently opened folders are listed.
- New: Sort notes into subfolders — drag notes and folders onto a folder, or right-click → Move to…; new notes and subfolders right in the tree (buttons or right-click), rename with F2. Renaming a note updates the `[[links]]` to it in the other notes. Open tabs follow when a note is moved or renamed.
- New: Graph of notes (View → Graph of Notes, Alt+G): every note of the folder and its `[[links]]` and links to other .md files as a network. Colors are the subfolders (click one in the legend to see only it), notes that are linked but not created yet are hollow (a click creates them). Hover shows a note’s links, click opens it, drag moves notes, wheel zooms, double-click fits; search highlights notes.
- New: Links tab in the side panel: the current note’s neighborhood as a small graph (depth 1–3), what links to it and what it links to.
- With a folder open, `[[Name]]` finds the note anywhere in it (the one next to the current note first), so moving notes into subfolders never breaks links. Dragging a note from the sidebar into the editor writes a `[[link]]` to it.
- Fixed: Word export on macOS and Linux left out pictures linked with Windows backslashes (`Bilder\Bild.png`).

## 1.10.2 — 2026-10-18
- Fixed: Word export left out pictures whose file name has spaces or umlauts when the link is written the usual way (`![Foto](Klasse%207b.png)`, as VS Code, Typora or Obsidian write it) — the Word file showed “[Bild: …]” instead. Such links, links in `<…>` and file:/// links now find the picture.

## 1.10.1 — 2026-10-15
- App icon with a picture of what the app does, like Slides and Plan Studio; the window and taskbar icon is now the same picture.

## 1.10.0 — 2026-10-15
- New: Export as Word (.docx) — headings, lists (also nested and numbered), tables, quotes, code, links, footnotes, pictures next to the file, diagrams and sketches as pictures, formulas (as text), citations and the reference list; A4 with page numbers. Written in Rust (docx.rs) without extra libraries.
- New: Export as PDF (File menu) — opens the print dialog; choose “Save as PDF”.
- New: Sources and citations. The Sources panel adds a source (key is made for you) to a `quellen` block; `[@key]` / `[@key, S. 12]` in the text become “(Müller 2020, S. 12)”, the block becomes the reference list (sorted by author). Unknown keys are marked red.
- New: File → New from Template: Referat, Facharbeit / Hausarbeit, Versuchsprotokoll, Unterrichtsnotiz, Lernzettel (German and English).
- New: Notes — `[[Name]]` links to Name.md in the same folder; a click opens it or creates it there.
- New: Sketches (Insert → Sketch, Ctrl+Shift+Y): draw with mouse or pen (pressure works); kept as a `sketch` block in the text, double-click in the preview to change it.
- Shared with all Studio apps (shared.rs / shared.js): theme and language follow the other apps and Studio Hub (also when you switch windows), and file dialogs open in the work folder chosen in Studio Hub.

## 1.9.1 — 2026-10-11
- Fixed: files that are not UTF-8 (older Windows files in Windows-1252 / ANSI) showed umlauts, ß and € as “�”, and saving destroyed those characters for good. They now open correctly and are saved back in their own encoding. If you type a character that encoding can’t hold (e.g. an emoji), the file is saved as UTF-8 and you get a note.
- Fixed: saving changed Windows line endings (CRLF) to LF and removed a UTF-8 BOM; UTF-16 files couldn’t be read. Files now keep their line endings, BOM and encoding. F5 / changes on disk are also detected correctly for CRLF files.

## 1.9.0 — 2026-10-11
- Loading information: opening a large document shows a card with its name while the preview is built (only when it takes a moment).

## 1.8.0 — 2026-10-11
- New: Settings → Shortcuts. Every menu command can get its own key: click it and press the new combination (with Ctrl or Alt, or a function key); Backspace removes a shortcut, ↺ or “Reset all” brings the defaults back. A key that another command used is moved (you get a note); system keys like Copy stay fixed. Menus, tooltips and Help → Keyboard Shortcuts show your keys.

## 1.7.0 — 2026-10-11
- New: Auto-hide bars (View menu, or Settings → General). The menu bar, toolbar, tool rail and status bar leave the window and slide in when the mouse touches their edge; they stay while a menu is open or you type in them. Alt alone shows the top bars (Escape or a click elsewhere hides them).

## 1.6.1 — 2026-10-11
- Spelling suggestions: the closest words come first, from both dictionaries (e.g. “wrold” → “world”).
- Faster checking of long documents.

## 1.6.0 — 2026-10-11
- Spelling & grammar check, German and English, entirely on your PC: misspelled words get a red wavy underline, grammar hints a blue one (doubled words, a small letter after the end of a sentence, spaces before punctuation, several spaces, a missing space after a comma, and in English “a”/“an” and “I”). Code, math, links and HTML are skipped.
- Right-click an underlined word for suggestions, “Add to dictionary” (a personal dictionary shared by all Studio apps) or “Ignore”. F7 or the status bar jumps to the next issue.
- Settings → Editor → Spelling & grammar: Automatic (German + English), German, English or Off.
- The portable .zip now includes the dictionaries (separate files with their own licenses, see dictionaries/README.md); the bare portable .exe has no spell check.

## 1.5.1 — 2026-10-11
- HTML export: the page is now put together and saved by the Rust core.
- Fixed: an HTML export made right after typing could miss the last changes.

## 1.5.0 — 2026-10-11
- More of the app runs in its Rust core: formatting commands (bold, italic, code, headings, lists, quotes, blocks), find & replace, word/character statistics and the outline now come from Rust. Undo (Ctrl+Z) works as before.
- The English and German texts are now language files (src-tauri/i18n) delivered by the Rust core.
- The table of contents and printing wait for the preview to be ready.

## 1.4.0 — 2026-10-10
- Markdown is now turned into HTML by the app's Rust core (pulldown-cmark) instead of a JavaScript library: GitHub-style tables, task lists, strikethrough, footnotes and bare links (https://…, www.…), math ($…$, $$…, `` `math ``) and Mermaid diagrams as before.
- The preview's line anchors for synchronized scrolling now come from Rust too.
- The syntax guide renders all its examples in one go.
## 1.3.5 — 2026-10-10
- Files changed by other programs are refreshed: open documents without unsaved edits reload by themselves (cursor and scroll position stay); if you have unsaved edits you get a hint instead.
- New: File → Refresh from Disk (F5) loads the newest version of the file (asks first if you have unsaved edits).

## 1.3.4 — 2026-10-10
- Icon fades swapped: dark themes now show the dark fade and light themes the light fade — in the menu bar, on the start screen and in the taskbar.

## 1.3.3 — 2026-10-10
- The app icon follows the theme: a light fade in dark themes, a dark fade in light themes — in the menu bar, on the start screen and in the window/taskbar icon.
- All Studio icons now have exactly the same rounded corners.

## 1.3.2 — 2026-10-10
- Synchronized scrolling now follows the content: each heading, paragraph, diagram, formula and code block in the editor lines up with the same block in the preview (in both directions), instead of just matching the scroll percentage.
- New app icon with a dark-to-bright blue fade, matching the Studio family look (also in the title bar and start screen).

## 1.3.1 — 2026-10-10
- The Windows taskbar and Alt+Tab now show the open document's name.

## 1.3.0 — 2026-10-10
- Right-click opens native Windows menus: editing and formatting in the editor, copy/export/print in the preview, save diagrams as SVG/PNG, close tabs.
- Copy and paste go through the system clipboard.
- Browser shortcuts (reload, back, print preview, caret browsing) are switched off.

## 1.2.0 — 2026-10-10
- New start screen when no document is open: New document, Open, Syntax guide and a list of recent files.

## 1.1.0 — 2026-10-10
- Diagrams with Mermaid: flowchart, sequence, class, state, Gantt, pie, mind map and timeline.
- Save any diagram as SVG or PNG; diagram reference cards and a new chapter in the syntax guide.

## 1.0.0 — 2026-10-10
- First desktop release: Markdown editor with live preview, LaTeX math (KaTeX), syntax highlighting.
- Settings dialog, English and German, themes Dark, Light, GitHub and GitHub Dark.
- Markdown and LaTeX reference panels, symbol palette, full syntax guide (F1), export to HTML, print / PDF.