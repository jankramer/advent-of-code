{
  description = "Advent of Code";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
    duckdb-overlay.url = "github:jankramer/duckdb-nix";
    duckdb-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      duckdb-overlay,
    }:
    let
      overlays = [
        (import rust-overlay)
      ];
      mkPkgs = system: import nixpkgs { inherit system overlays; };

      mkShellForSystem =
        system:
        with (mkPkgs system);
        mkShell {
          buildInputs = [
            (rust-bin.stable.latest.default.override { extensions = [ "rust-src" ]; })
            nixfmt
            (duckdb-overlay.packages.${system}.default.withExtensions (e: [ e.core_functions ]))
          ];
        };
    in
    {
      devShells.aarch64-darwin.default = mkShellForSystem "aarch64-darwin";
      devShells.x86_64-linux.default = mkShellForSystem "x86_64-linux";
    };
}
