//! Where Lernstudio keeps its data, and which system fonts it borrows.
//!
//! Both differ per platform: macOS wants the collection under
//! `~/Library/Application Support` (an app bundle is signed and read-only) and
//! ships different fonts than Windows.

use std::path::PathBuf;

/// True on macOS, where keyboard shortcuts are shown as ⌘ and the menu bar is
/// owned by the system.
pub const IS_APPLE: bool = cfg!(target_os = "macos");

/// How this platform spells the shortcut modifier in UI text.
pub fn mod_key() -> &'static str {
    if IS_APPLE {
        "⌘"
    } else {
        "Strg"
    }
}

/// "Strg + Z" on Windows, "⌘Z" on macOS.
pub fn shortcut(key: &str) -> String {
    if IS_APPLE {
        format!("{}{key}", mod_key())
    } else {
        format!("{} + {key}", mod_key())
    }
}

/// Directories the collection may live in, best first.
///
/// `LERNSTUDIO_HOME` wins when it is set; the caller tries each candidate and
/// keeps the first one it can write to.
pub fn data_dir_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("Lernstudio"),
            );
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            candidates.push(PathBuf::from(appdata).join("Lernstudio"));
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            candidates.push(
                PathBuf::from(profile)
                    .join("AppData")
                    .join("Roaming")
                    .join("Lernstudio"),
            );
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            candidates.push(PathBuf::from(xdg).join("Lernstudio"));
        }
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(PathBuf::from(home).join(".local/share/Lernstudio"));
        }
    }

    // Portable/self-contained fallback: beside the working directory, then a
    // temp folder so the app still starts on a locked-down machine.
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("lernstudio-data"));
    }
    candidates.push(std::env::temp_dir().join("Lernstudio"));
    candidates
}

/// Candidate UI fonts, best first. Only files with a plain TrueType/OpenType
/// header are tried, because egui panics on unreadable font data.
pub fn ui_fonts(kind: FontKind) -> &'static [&'static str] {
    #[cfg(target_os = "macos")]
    {
        match kind {
            FontKind::Regular => &[
                "/System/Library/Fonts/Supplemental/Arial.ttf",
                "/System/Library/Fonts/Supplemental/Verdana.ttf",
                "/Library/Fonts/Arial.ttf",
            ],
            FontKind::Semibold => &[
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
                "/System/Library/Fonts/Supplemental/Verdana Bold.ttf",
                "/Library/Fonts/Arial Bold.ttf",
            ],
            FontKind::Emoji => &[
                "/System/Library/Fonts/Apple Color Emoji.ttc",
                "/System/Library/Fonts/Supplemental/Apple Symbols.ttf",
            ],
            FontKind::Symbol => &["/System/Library/Fonts/Supplemental/Apple Symbols.ttf"],
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        match kind {
            FontKind::Regular => &[
                "C:/Windows/Fonts/segoeui.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            ],
            FontKind::Semibold => &[
                "C:/Windows/Fonts/seguisb.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
            ],
            FontKind::Emoji => &[
                "C:/Windows/Fonts/seguiemj.ttf",
                "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            ],
            FontKind::Symbol => &[
                "C:/Windows/Fonts/seguisym.ttf",
                "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Regular,
    Semibold,
    Emoji,
    Symbol,
}

/// True when the bytes look like a single font face egui's parser accepts.
/// Font collections (`ttcf`) and bitmap/vector fonts are rejected so a system
/// file that changed format can never crash the app.
pub fn looks_like_font(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    let tag = [bytes[0], bytes[1], bytes[2], bytes[3]];
    tag == [0x00, 0x01, 0x00, 0x00] || &tag == b"true" || &tag == b"OTTO"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_always_end_in_a_temp_folder() {
        let candidates = data_dir_candidates();
        assert!(candidates.len() >= 2, "at least the fallbacks");
        assert_eq!(candidates.last().unwrap(), &std::env::temp_dir().join("Lernstudio"));
    }

    #[test]
    fn font_detection_rejects_collections_and_empty_data() {
        assert!(!looks_like_font(&[]));
        assert!(!looks_like_font(b"ttcf00000000"));
        assert!(!looks_like_font(b"wOFF00000000"));
        assert!(looks_like_font(&[0x00, 0x01, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0]));
    }
}
