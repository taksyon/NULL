fn main() {
    // Only this file matters here. Without the line, every change to a text file or a
    // picture would compile the whole game again.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-link-arg=-l:libSDL2-2.0.so.0");
    println!("cargo:rustc-link-arg=-l:libGL.so.1");
}
