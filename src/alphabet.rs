//! The city writes in the Latin alphabet: a check that no other writing comes back.
//!
//! Signs, labels, price tags and subtitles are drawn from words in src, tools and assets, so it is
//! enough to read these files. What is only in a picture nobody can check here: after packing new
//! photographs or models, look at them.
use std::path::Path;

/// Chinese characters, kana, hangul, and the wide forms of Latin letters that come with them.
fn foreign(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11ff | 0x2e80..=0x9fff | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xf900..=0xfaff | 0xfe30..=0xfe4f | 0xff00..=0xffef | 0x1b000..=0x1b2ff | 0x20000..=0x3ffff)
}

fn search(folder: &Path, found: &mut Vec<String>, read: &mut usize) {
    let Ok(all) = std::fs::read_dir(folder) else { return };
    for path in all.flatten().map(|e| e.path()) {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // The downloaded originals and what is packed from them are not text.
        if path.is_dir() {
            if !matches!(name.as_str(), "source" | "packed" | "__pycache__") {
                search(&path, found, read);
            }
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        *read += 1;
        // Python and JSON can also write a character as its number.
        for (i, line) in text.lines().enumerate() {
            let hidden = line.split("\\u").skip(1).filter_map(|s| u32::from_str_radix(s.trim_start_matches('{').get(..4)?, 16).ok()).filter_map(char::from_u32).any(foreign);
            if hidden || line.chars().any(foreign) {
                found.push(format!("{}:{}", path.display(), i + 1));
            }
        }
    }
}

#[test]
fn everything_in_the_city_is_written_in_the_latin_alphabet() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut found, mut read) = (vec![], 0);
    for folder in ["src", "tools", "assets", "dev"] {
        search(&root.join(folder), &mut found, &mut read);
    }
    assert!(read > 300, "only {read} files read");
    assert!(found.is_empty(), "{}", found.join("\n"));
    // The check itself notices them.
    assert!([0x30e9, 0x9eba, 0xd55c, 0xff21].into_iter().filter_map(char::from_u32).all(foreign));
    assert!(!"Café \u{2013} \u{b7} 2189 \u{2192}".chars().any(foreign));
}
