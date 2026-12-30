use std::path::PathBuf;

fn main() {
    // Only this file and the question below matter here. Without the line, every change to
    // a text file or a picture would compile the whole game again.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg=-l:libSDL2-2.0.so.0");
    println!("cargo:rustc-link-arg=-l:libGL.so.1");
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
