use std::path::PathBuf;

/// Every file of the source that ends in .rs, in the same order everywhere.
fn sources(folder: &std::path::Path, list: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, list);
        } else if path.extension().is_some_and(|e| e == "rs") {
            list.push(path);
        }
    }
    list.sort();
}

/// Windows only hands out the drawing functions of 1997 by name. Everything newer has to be asked
/// for once the window is there. So every drawing function that the source names becomes a jump
/// through a table here, and src/windows.rs fills the table when the game starts.
fn windows(list: &[PathBuf]) {
    let mut names = std::collections::BTreeSet::new();
    for path in list {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        for start in ["fn gl", "link_name = \"gl"] {
            for (at, _) in text.match_indices(start) {
                let rest = &text[at + start.len() - 2..];
                let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                if name.len() > 2 && name.as_bytes()[2].is_ascii_uppercase() {
                    names.insert(name);
                }
            }
        }
    }
    let mut out = String::from("std::arch::global_asm!(\n");
    for (n, name) in names.iter().enumerate() {
        out += &format!("    \".globl {name}\", \"{name}: jmp qword ptr [rip + null_gl_table + {}]\",\n", n * 8);
    }
    out += ");\n";
    out += &format!("pub const NAMES: [&str; {}] = [\n", names.len());
    for name in &names {
        out += &format!("    \"{name}\\0\",\n");
    }
    out += "];\n";
    let folder = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo names a folder for what is made"));
    std::fs::write(folder.join("gl.rs"), out).expect("the table of drawing functions can be written");
    // The linker takes what it needs to know straight from the library that is shipped: the
    // official SDL2 for Windows. One built here from source came without OpenGL for the desktop.
    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo says where the project is"));
    println!("cargo:rustc-link-search=native={}", here.join("assets/windows").display());
    println!("cargo:rustc-link-lib=dylib=SDL2");
}

fn main() {
    // Only this file, the source and the question below matter here. Without the line, every
    // change to a text file or a picture would compile the whole game again.
    println!("cargo:rerun-if-changed=build.rs");
    // Light that was worked out by another source is of no use (src/kept.rs).
    let mut list = Vec::new();
    sources(std::path::Path::new("src"), &mut list);
    let mut sum = 0xcbf2_9ce4_8422_2325u64;
    for path in &list {
        println!("cargo:rerun-if-changed={}", path.display());
        for b in std::fs::read(path).unwrap_or_default() {
            sum = (sum ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    // Another compiler may round differently.
    for b in std::env::var("RUSTC").ok().and_then(|r| std::process::Command::new(r).arg("-V").output().ok()).map(|o| o.stdout).unwrap_or_default() {
        sum = (sum ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    println!("cargo:rustc-env=NULL_SOURCE={sum:016x}");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        windows(&list);
    } else {
        println!("cargo:rustc-link-arg=-l:libSDL2-2.0.so.0");
        println!("cargo:rustc-link-arg=-l:libGL.so.1");
    }
    // Some tests look at the packed models and movements themselves. Those files are too big
    // for git, so a fresh copy of the project comes without them. There these tests show up
    // as ignored instead of failing.
    println!("cargo:rustc-check-cfg=cfg(packed)");
    println!("cargo:rerun-if-env-changed=NULL_ASSETS");
    let folder = std::env::var_os("NULL_ASSETS").map_or(PathBuf::from("assets/packed"), PathBuf::from);
    let clips = folder.join("clips.nac");
    // The player's suit is younger than the release that a fresh copy may have fetched.
    if clips.is_file() && folder.join("suit.nac").is_file() {
        println!("cargo:rustc-cfg=packed");
        println!("cargo:rerun-if-changed={}", clips.display());
    } else {
        // Look again as soon as something appears.
        println!("cargo:rerun-if-changed=assets");
    }
}
