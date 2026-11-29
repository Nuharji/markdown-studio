//! The font Progressive Punctuation (progressivepunctuation.com): 14 extra punctuation marks (irony, sarcasm,
//! interrobang, …) on U+E000–E00D. It is built into the program and
//! - shown in the app (ui/fonts, `@font-face` in ui/index.html),
//! - embedded into HTML exports (`font_face_css`),
//! - set on those characters in Word exports (docx.rs),
//! - installed for the user on every start if it is missing, so Word, Pages, LibreOffice … show the marks too.

use std::path::{Path, PathBuf};

/// The family name inside the font file — the same in CSS, Word and the system.
pub const FAMILY: &str = "progressive-punctuation";
const TTF: &[u8] = include_bytes!("../../ui/fonts/progressive-punctuation.ttf");
const WOFF: &[u8] = include_bytes!("../../ui/fonts/progressive-punctuation.woff");
const FILE: &str = "progressive-punctuation.ttf";

/// A character of the font (U+E000–E00D).
pub fn is_mark(c: char) -> bool {
    ('\u{e000}'..='\u{e00d}').contains(&c)
}

/// `@font-face` with the font as a data: URL, for pages that have to work on their own (HTML export).
pub fn font_face_css() -> String {
    format!(
        "@font-face{{font-family:\"{FAMILY}\";src:url(data:font/woff;base64,{}) format(\"woff\");font-weight:normal;font-style:normal;unicode-range:U+E000-E00D}}",
        crate::images::base64(WOFF)
    )
}

/// The user's font folder (no admin rights needed).
fn font_dir() -> Option<PathBuf> {
    let env = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library").join("Fonts"))
    } else if cfg!(windows) {
        env("LOCALAPPDATA").map(|l| l.join("Microsoft").join("Windows").join("Fonts"))
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local").join("share"))).map(|d| d.join("fonts"))
    }
}

/// Puts the font into `dir` unless a file of that name is there already (it's never overwritten).
/// Some(path) when it was written now.
fn install_into(dir: &Path) -> std::io::Result<Option<PathBuf>> {
    let target = dir.join(FILE);
    if target.exists() { return Ok(None); }
    std::fs::create_dir_all(dir)?;
    // Write next to it and rename, so a half-written font never shows up.
    let tmp = dir.join(format!(".{FILE}.part"));
    std::fs::write(&tmp, TTF)?;
    std::fs::rename(&tmp, &target)?;
    Ok(Some(target))
}

/// Installs the font for this user in the background (at every start; does nothing if it's there).
pub fn install() {
    std::thread::spawn(|| {
        let Some(dir) = font_dir() else { return };
        let written = match install_into(&dir) {
            Ok(w) => w,
            Err(e) => { eprintln!("Progressive Punctuation: could not install the font into {}: {e}", dir.display()); return; }
        };
        #[cfg(windows)]
        register_windows(&dir.join(FILE));
        #[cfg(all(unix, not(target_os = "macos")))]
        if written.is_some() {
            let _ = std::process::Command::new("fc-cache").arg("-f").arg(&dir)
                .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        }
        let _ = written;
    });
}

/// Windows needs a per-user font to be listed in the registry as well.
#[cfg(windows)]
fn register_windows(file: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("reg")
        .args(["add", r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Fonts", "/v", "progressive-punctuation (TrueType)", "/t", "REG_SZ", "/d"])
        .arg(file)
        .arg("/f")
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_font() {
        // A TrueType file whose family is "progressive-punctuation", and a WOFF.
        assert_eq!(&TTF[..4], &[0, 1, 0, 0]);
        assert!(TTF.windows(FAMILY.len()).any(|w| w == FAMILY.as_bytes()));
        assert_eq!(&WOFF[..4], b"wOFF");
        let css = font_face_css();
        assert!(css.starts_with("@font-face{font-family:\"progressive-punctuation\";src:url(data:font/woff;base64,d09GR"));
        assert!(is_mark('\u{e009}') && is_mark('\u{e000}') && is_mark('\u{e00d}') && !is_mark('\u{e00e}') && !is_mark('?'));
    }

    #[test]
    fn installs_once_and_never_overwrites() {
        let dir = std::env::temp_dir().join("md-font-install-test");
        let _ = std::fs::remove_dir_all(&dir);
        let first = install_into(&dir).unwrap().unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), TTF);
        assert!(install_into(&dir).unwrap().is_none());
        std::fs::write(&first, b"user's own").unwrap();
        assert!(install_into(&dir).unwrap().is_none());
        assert_eq!(std::fs::read(&first).unwrap(), b"user's own");
        assert!(!dir.join(format!(".{FILE}.part")).exists());
    }
}
