# The `muninn` binary, statically linked against musl, with the web app embedded (ADR 0014). The
# pinned toolchain cross-compiles: `pkgsStatic.makeRustPlatform` would also link the build scripts
# statically against glibc, and they crash.
{ lib, stdenv, pkgsStatic, rustPlatform, rustToolchain, web }:
let
  workspace = (lib.importTOML ../Cargo.toml).workspace;
  musl = pkgsStatic.stdenv;
  target = musl.hostPlatform.rust.rustcTarget;
  targetVar = lib.toUpper (lib.replaceStrings [ "-" ] [ "_" ] target);
  cc = "${musl.cc}/bin/${musl.cc.targetPrefix}cc";
in
stdenv.mkDerivation {
  pname = "muninn";
  inherit (workspace.package) version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../README.md
      ../crates
      ../tests/architecture
    ];
  };
  cargoDeps = rustPlatform.importCargoLock { lockFile = ../Cargo.lock; };
  nativeBuildInputs = [ rustPlatform.cargoSetupHook rustToolchain ];

  # For the bundled SQLite, and to link the binary.
  "CC_${lib.replaceStrings [ "-" ] [ "_" ] target}" = cc;
  "CARGO_TARGET_${targetVar}_LINKER" = cc;

  buildPhase = ''
    runHook preBuild
    # nixpkgs' Cargo hook asks for a system SQLite; Muninn ships the bundled one (ADR 0004).
    unset LIBSQLITE3_SYS_USE_PKG_CONFIG
    mkdir -p web
    cp -r ${web} web/dist
    cargo build --offline --release --target ${target} --package muninn --features web -j $NIX_BUILD_CORES
    runHook postBuild
  '';
  # `just check` runs the tests; the image job runs the built image.
  installPhase = ''
    runHook preInstall
    install -D target/${target}/release/muninn $out/bin/muninn
    runHook postInstall
  '';
}
