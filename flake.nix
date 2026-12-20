{
  description = "The outline and the median of every stroke of every glyph of Make Me a Hanzi";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    makemeahanzi = {
      url = "github:skishore/makemeahanzi";
      flake = false;
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      makemeahanzi,
      rust-overlay,
      crane,
      treefmt-nix,
    }:
    let
      inherit (nixpkgs) lib;
      forAllSystems =
        f:
        lib.genAttrs [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ] (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ (import rust-overlay) ];
            }
          )
        );
      date = self.lastModifiedDate;
      day = "${builtins.substring 0 4 date}-${builtins.substring 4 2 date}-${builtins.substring 6 2 date}";

      project =
        pkgs:
        let
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
          cargo = {
            pname = "chars-makemeahanzi";
            version = "1.0.0";
            src = craneLib.cleanCargoSource ./.;
            strictDeps = true;
          };
          cargoArtifacts = craneLib.buildDepsOnly cargo;
          builder = craneLib.buildPackage (
            cargo
            // {
              inherit cargoArtifacts;
              cargoExtraArgs = "-p chars-makemeahanzi-builder";
              doCheck = false;
            }
          );
          dataset =
            pkgs.runCommand "chars-makemeahanzi"
              {
                meta = {
                  description = "The outline and the median of every stroke of every glyph of Make Me a Hanzi";
                  homepage = "https://github.com/shanzhu-lab/chars-makemeahanzi";
                  license = [ lib.licenses.arphicpl ];
                };
              }
              ''
                ${builder}/bin/chars-makemeahanzi-builder build \
                  --makemeahanzi ${makemeahanzi} \
                  --rev ${makemeahanzi.rev} \
                  --licenses ${pkgs.spdx-license-list-data.text}/text \
                  --day ${day} \
                  --out $out
              '';
          treefmt = treefmt-nix.lib.evalModule pkgs {
            projectRootFile = "flake.nix";
            programs = {
              nixfmt.enable = true;
              taplo.enable = true;
              rustfmt = {
                enable = true;
                package = toolchain;
                edition = "2024";
              };
              dprint = {
                enable = true;
                includes = [
                  "*.md"
                  "*.json"
                  "*.yaml"
                  "*.yml"
                ];
                settings = {
                  markdown.textWrap = "maintain";
                  plugins = pkgs.dprint-plugins.getPluginList (
                    plugins: with plugins; [
                      dprint-plugin-markdown
                      dprint-plugin-json
                      g-plane-pretty_yaml
                    ]
                  );
                };
              };
            };
            settings.formatter.dprint.options = [ "--no-gitignore" ];
            settings.global.excludes = [
              "LICENSES/*"
              "*/LICENSE-*"
              "source/*"
            ];
          };
        in
        {
          inherit
            toolchain
            craneLib
            cargo
            cargoArtifacts
            builder
            dataset
            treefmt
            ;
        };
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          inherit (project pkgs) dataset;
        in
        {
          default = dataset;
          chars-makemeahanzi = dataset;
        }
      );

      checks = forAllSystems (
        pkgs:
        let
          p = project pkgs;
        in
        {
          package = p.dataset;
          tests = p.craneLib.cargoNextest (p.cargo // { inherit (p) cargoArtifacts; });
          read = pkgs.runCommand "chars-makemeahanzi-read" { } ''
            ${p.builder}/bin/chars-makemeahanzi-builder check --result ${p.dataset}
            touch $out
          '';
          formatting = p.treefmt.config.build.check self;
        }
      );

      devShells = forAllSystems (
        pkgs:
        let
          p = project pkgs;
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              p.toolchain
              p.treefmt.config.build.wrapper
              prek
              typos
              reuse
              statix
              deadnix
              actionlint
              zizmor
              cargo-deny
              cargo-nextest
              cargo-shear
            ];
          };
        }
      );

      formatter = forAllSystems (pkgs: (project pkgs).treefmt.config.build.wrapper);
    };
}
