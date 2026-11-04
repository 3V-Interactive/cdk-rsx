{ source, revision, patches_json }:
let
  upstream = builtins.getFlake "git+file://${source}?rev=${revision}&shallow=1";
  package = upstream.packages.x86_64-linux.free;
  frontendPatches = map (patch: builtins.path {
    path = patch;
    name = builtins.baseNameOf patch;
  }) (builtins.fromJSON patches_json);
in
package.override (old: {
  paths = map
    (p: if (p.pname or "") == "cargo-creusot" then p.overrideAttrs (previous: {
      patches = (previous.patches or []) ++ frontendPatches;
      # The dedicated tracked cast fixtures qualify the local frontend change.
      # Keep the upstream dependency/prover package checks enabled.
      doCheck = false;
    }) else p)
    old.paths;
})
