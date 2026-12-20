# How the build works

The workspace has two crates:
`types/`, the crate `chars-makemeahanzi` with the types of the dataset, and `builder/`, the binary `chars-makemeahanzi-builder` that writes `result/` through them.
`nix build` builds the binary with crane and runs it on `graphics.txt` of the pinned Make Me a Hanzi.

## The source

Make Me a Hanzi is the flake input `makemeahanzi`, pinned to a commit by `flake.lock`.
Only its `graphics.txt` is read, one JSON object per line with a glyph, the outlines of its strokes and their medians.
Its `dictionary.txt`, under another license, is not read.

The builder reads every line, and fails on any that does not fit:
a field it does not know, a glyph that is not one character or comes twice, a glyph without strokes, strokes and medians that do not pair up, a median without points, or a path with a command other than `M`, `L`, `Q`, `C` and `Z`, or with the wrong count of numbers for its command.
A few points of the outlines lie between whole numbers, and go to the grid like the others.

## The build

`chars-makemeahanzi-builder build` reads `graphics.txt` and writes:

- `strokes.json`, through the types of the crate, as [`SCHEMA.md`](SCHEMA.md) describes,
- `schema/strokes.schema.json`, from the same types,
- `NOTICE.md`, from the same values as `meta`, so the two cannot disagree,
- `LICENSES/`, the texts of the Arphic Public License for the data, and of MIT and Apache-2.0 for the schema, from `spdx-license-list-data` of nixpkgs.

The day in the notice is the day of the commit the build is made from, which the flake passes as `--day`.
`nix flake check` builds the dataset, runs the tests, reads `result/` back through the crate with `chars-makemeahanzi-builder check`, and checks the formatting.
CI also rebuilds the dataset with `nix build --rebuild`, which fails when a second build differs from the first.

## When Make Me a Hanzi changes

1. Take its newest commit with `nix flake update makemeahanzi`.
2. Run `nix build` and `nix flake check`.
3. Compare the new `strokes.json` with the one of the last release, glyph by glyph.
   A new glyph or a changed stroke is a minor release, a correction a patch.
4. If the format of `strokes.json` changes, raise `SCHEMA` in the types crate, and release a new major version.

An outline or a stroke order of Make Me a Hanzi that is wrong is corrected in a file kept by hand in this repository, which the builder applies over `graphics.txt`, under the Arphic Public License as the outlines are.
Should the upstream repository go away, `graphics.txt` is saved in `source/` and the flake input goes.

A release is a tag `v<major>.<minor>.<patch>` on `main`.
The release workflow builds `result/` and attaches it as `chars-makemeahanzi-<tag>.tar.gz` with its SHA-256.
