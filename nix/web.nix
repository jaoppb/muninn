# The built web app (web/dist). Its dependencies are a fixed-output fetch whose hash is recorded in
# pnpm-deps.json, beside the checksum of the lockfile it was taken from: `just pnpm-hash` writes both.
{ lib, stdenvNoCC, nodejs_24, pnpm_12, pnpmConfigHook, fetchPnpmDeps }:
let
  recorded = lib.importJSON ./pnpm-deps.json;
  src = lib.fileset.toSource {
    root = ../web;
    fileset = ../web;
  };
  checked =
    if builtins.hashFile "sha256" ../web/pnpm-lock.yaml == recorded.lockfile then recorded.hash
    else throw "web/pnpm-lock.yaml changed: run 'just pnpm-hash' and commit nix/pnpm-deps.json";
in
stdenvNoCC.mkDerivation (finalAttrs: {
  pname = "muninn-web";
  version = "0";
  inherit src;
  pnpmDeps = fetchPnpmDeps {
    inherit (finalAttrs) pname version src;
    pnpm = pnpm_12;
    fetcherVersion = 4;
    hash = checked;
  };
  nativeBuildInputs = [ nodejs_24 pnpm_12 pnpmConfigHook ];
  buildPhase = ''
    runHook preBuild
    pnpm exec vite build
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    cp -r dist $out
    runHook postInstall
  '';
})
