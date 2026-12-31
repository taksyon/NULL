# The compiler for a Windows program, built from Linux: dev/windows uses this.
{ pkgs ? import <nixpkgs> {} }:
let w = pkgs.pkgsCross.mingwW64; in
w.mkShell {
    nativeBuildInputs = [ w.buildPackages.rustc w.buildPackages.cargo pkgs.zip ];
    buildInputs = [ w.windows.pthreads ];
}
