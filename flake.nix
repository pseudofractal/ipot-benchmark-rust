{
  description = "ipot-demo";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc
          cargo
          pkg-config
          openblas
          gfortran
          gcc
        ];

        OPENBLAS_DIR = "${pkgs.openblas}";

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.openblas
          pkgs.gcc.cc
        ];

        LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.openblas
          pkgs.gcc.cc
        ];

        NIX_LDFLAGS = "-L${pkgs.gcc.cc.lib}/lib";

        RUSTFLAGS = "-C target-cpu=native";
      };
    };
}
