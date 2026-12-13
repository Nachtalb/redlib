{
  description = "Redlib: Private front-end for Reddit";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    crane.url = "github:ipetkov/crane";

    flake-utils.url = "github:numtide/flake-utils";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, crane, flake-utils, rust-overlay, ... }:
    flake-utils.lib.eachSystem [ "x86_64-linux" "aarch64-linux" ] (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        inherit (pkgs) lib;

        target = {
          x86_64-linux = "x86_64-unknown-linux-musl";
          aarch64-linux = "aarch64-unknown-linux-musl";
        }.${system};

        # cc-rs reads CC_<triple> with underscores; cargo reads
        # CARGO_TARGET_<TRIPLE>_LINKER upper-cased.
        targetEnv = builtins.replaceStrings [ "-" ] [ "_" ] target;
        targetEnvUpper = lib.toUpper targetEnv;

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          targets = [ target ];
        };

        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;


        src = lib.cleanSourceWith {
          src = craneLib.path ./.;
          filter = path: type:
            (lib.hasInfix "/templates/" path) ||
            (lib.hasInfix "/static/" path) ||
            (craneLib.filterCargoSources path type);
        };

        muslCc = pkgs.pkgsMusl.stdenv.cc;

        buildInputs = with pkgs; [
          git
          cmake
          gnumake
          perl
          go
        ];

        redlib = craneLib.buildPackage ({
          inherit src;
          strictDeps = true;
          doCheck = false;

          nativeBuildInputs = buildInputs;

          # bindgen (btls-sys) needs libclang at build-script time, and must
          # parse musl target headers, not the glibc host's.
          LIBCLANG_PATH = "${pkgs.libclang.lib}/lib";
          BINDGEN_EXTRA_CLANG_ARGS = "-isystem ${pkgs.pkgsMusl.musl.dev}/include";

          CARGO_BUILD_TARGET = target;
          CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static -L ${pkgs.pkgsMusl.gcc.cc}/lib";

          meta = {
            mainProgram = "redlib";
            description = "Private front-end for Reddit";
            homepage = "https://github.com/Nachtalb/redlib";
            license = lib.licenses.agpl3Only;
            platforms = [ "x86_64-linux" "aarch64-linux" ];
          };
        } // {
          "CC_${targetEnv}" = "${muslCc}/bin/cc";
          "CXX_${targetEnv}" = "${muslCc}/bin/c++";
          "AS_${targetEnv}" = "${muslCc}/bin/cc";

          "CARGO_TARGET_${targetEnvUpper}_LINKER" = "${muslCc}/bin/cc";
        });
      in
      {
        checks = {
          my-crate = redlib;
        };

        devShells.default = craneLib.devShell {
          packages = buildInputs;
        };

        packages.default = redlib;
        packages.docker = pkgs.dockerTools.buildImage {
          name = "ghcr.io/nachtalb/redlib";
          tag = "latest";
          created = "now";
          copyToRoot = with pkgs.dockerTools; [ caCertificates fakeNss ];
          config.Cmd = "${redlib}/bin/redlib";
        };
      });
}
