{
  description = "Muninn developer environment";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    tools = {
      url = "github:jaoppb/tools/v0.7.0";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay, tools }:
    let
      forAllSystems = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" ];
      pkgsFor = system: import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
    in
    {
      # The only supported toolchain: pinned by flake.lock and rust-toolchain.toml. The justfile
      # refuses to run outside it (MUNINN_DEVSHELL).
      devShells = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        in
        {
          default = pkgs.mkShell {
            packages = [
              rustToolchain
              pkgs.cargo-nextest
              pkgs.cargo-deny
              pkgs.just
              pkgs.lefthook
              pkgs.rumdl
              pkgs.gh
              pkgs.jq
              pkgs.actionlint
              pkgs.shellcheck
              pkgs.oasdiff
              pkgs.nodejs_24
              pkgs.pnpm
              tools.packages.${system}.default
            ];
            MUNINN_DEVSHELL = "1";
          };
        });
    };
}
