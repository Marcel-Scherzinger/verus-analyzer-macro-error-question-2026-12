{
  description = "";

  inputs = {
    flake-parts.url = "github:hercules-ci/flake-parts";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    my-verus-config = {
      url = "git+https://codeberg.org/marcel-scherzinger/my-verus-config";
      inputs.fenix.follows = "fenix";
      inputs.flake-parts.follows = "flake-parts";
    };
  };

  outputs = inputs @ {flake-parts, ...}:
    flake-parts.lib.mkFlake {inherit inputs;} {
      imports = [
        # To import an internal flake module: ./other.nix
        # To import an external flake module:
        #   1. Add foo to inputs
        #   2. Add foo as a parameter to the outputs function
        #   3. Add here: foo.flakeModule
        inputs.flake-parts.flakeModules.easyOverlay
      ];
      systems = ["x86_64-linux"];
      perSystem = {
        inputs',
        pkgs,
        self',
        ...
      }: {
        devShells.default = self'.devShells.alias;

        # This shell will add aliases, so
        # the binary rust-analyzer will point to verus-analyzer and
        # rustfmt to verusfmt
        devShells.alias = pkgs.mkShell {
          inputsFrom = [inputs'.my-verus-config.devShells.alias];
          nativeBuildInputs = [
            pkgs.cargo-expand
          ];
        };
        # This provides a version of the real rust-analyzer,
        # verus-analyzer is available as well, but only without alias
        devShells.no-alias = pkgs.mkShell {
          inputsFrom = [inputs'.my-verus-config.devShells.default];
          nativeBuildInputs = [
            pkgs.cargo-expand
          ];
        };
        packages.verus = inputs'.my-verus-config.packages.verus;
        packages.verusfmt = inputs'.my-verus-config.packages.verusfmt;
        packages.verus-analyzer = inputs'.my-verus-config.packages.verus-analyzer;

        formatter = pkgs.alejandra;
      };
    };
}
