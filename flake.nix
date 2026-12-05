{
  description = "UrodLauncher 2.0.0 Pre-Release for NixOS (x86_64)";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/c56a87d8e41ce69bd2af57eb35dcc117a9dfca33";
  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      package = pkgs.callPackage ./packaging/nix {
        src = pkgs.fetchurl {
          url = "https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb";
          hash = "sha256-OvZBrxfjnH645bJKJn26IDcQ94bqX17aE1ZOnTec27s=";
        };
      };
    in {
      packages.${system} = { default = package; urod-launcher = package; };
      apps.${system}.default = { type = "app"; program = "${package}/bin/urod-launcher"; };
    };
}
