{
  description = "axe - command line tool";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let pkgs = import nixpkgs { inherit system; };
      in {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "axe";
          version = "git";
          src = ./.;
          cargoLock = {
            lockFile = ./Cargo.lock;
            outputHashes = {
              "patrol-0.4.0" =
                "sha256-6tHdMJgMLvE4kZa2II2jbsm4ZDUq8Jekiylhi6Bs6dk=";
            };
          };
          cargoBuildFlags = [ "--locked" ];
        };

        apps.default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/axe";
        };

        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [ rustc cargo rust-analyzer ];
        };
      });
}
