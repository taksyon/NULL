{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
    packages = with pkgs; [ cargo rustc rustfmt python3 SDL2 libGL ];
    LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [ pkgs.SDL2 pkgs.libGL ];
}
