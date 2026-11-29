{
  description = "Staadium development environment with Windows MSVC cross-compilation";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f system);
    in
    {
      devShells = forAllSystems (system:
        let
          overlays = [ (import rust-overlay) ];
          pkgs = import nixpkgs {
            inherit system overlays;
          };
          rustToolchain = pkgs.rust-bin.stable.latest.default.override {
            extensions = [
              "rust-src"
              "clippy"
              "rustfmt"
            ];
            targets = [
              "x86_64-unknown-linux-gnu"
              "x86_64-pc-windows-msvc"
            ];
          };
        in
        {
          default = pkgs.mkShell {
            packages = [
              rustToolchain
              pkgs.cargo-xwin
              pkgs.llvmPackages.clang
              pkgs.llvmPackages.lld
              pkgs.llvmPackages.bintools
            ];

            shellHook = ''
              export XWIN_CACHE_DIR="''${XWIN_CACHE_DIR:-$PWD/.xwin-cache}"
            '';
          };
        });
    };
}
