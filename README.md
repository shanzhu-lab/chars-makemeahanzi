# chars-makemeahanzi

[![CI](https://github.com/shanzhu-lab/chars-makemeahanzi/actions/workflows/ci.yml/badge.svg)](https://github.com/shanzhu-lab/chars-makemeahanzi/actions/workflows/ci.yml)

`chars-makemeahanzi` builds `graphics.txt` of [Make Me a Hanzi](https://github.com/skishore/makemeahanzi) into one JSON file keyed by character, with the outline and the median of every stroke of its 9,574 glyphs in the order they are written. It keeps every glyph and stroke as Make Me a Hanzi has it, with every point of an outline moved to a grid of 4, which no eye can tell, and written relative to the point before. The outlines are the work of Arphic Technology, by way of Shaunak Kishore, and are under the [Arphic Public License](https://spdx.org/licenses/Arphic-1999.html).

## Contents

`nix build` writes `result/`:

| File           | Holds                                                       |
| -------------- | ----------------------------------------------------------- |
| `strokes.json` | every glyph, with the outline and the median of each stroke |
| `schema/`      | the JSON Schema of each JSON file                           |
| `NOTICE.md`    | the source, author and license of each file                 |
| `LICENSES/`    | the text of each license                                    |

[`docs/SCHEMA.md`](docs/SCHEMA.md) describes the format.

## Usage

Download the archive of a [release](https://github.com/shanzhu-lab/chars-makemeahanzi/releases). Releases follow Semantic Versioning, and the major version is the schema version of the build.

With Nix, build it, or take the flake as an input and use its `packages.<system>.default`:

```sh
nix build github:shanzhu-lab/chars-makemeahanzi
```

From Rust, read it through the crate, pinned to a commit:

```toml
chars-makemeahanzi = { git = "https://github.com/shanzhu-lab/chars-makemeahanzi", rev = "<commit>" }
```

## Development

```sh
nix develop            # the dev shell, or `direnv allow` once
nix build              # result/
nix flake check        # the build, the tests and the formatting
nix fmt                # format every file
prek install           # run the hooks before every commit
prek run --all-files   # run them by hand
nix flake update makemeahanzi   # take the newest commit of Make Me a Hanzi
```

[`docs/BUILD.md`](docs/BUILD.md) says how the build works.

## Sources

| Source                                                      | Author                                                | License                                                   | Pinned by                       |
| ----------------------------------------------------------- | ----------------------------------------------------- | --------------------------------------------------------- | ------------------------------- |
| [Make Me a Hanzi](https://github.com/skishore/makemeahanzi) | Shaunak Kishore, after the fonts of Arphic Technology | [Arphic-1999](https://spdx.org/licenses/Arphic-1999.html) | `flake.lock`, as `makemeahanzi` |

The Arphic Public License asks that a changed copy says how and when it was changed, and goes with the text of the license, which `meta.notice`, `NOTICE.md` and `LICENSES/` do.

## License

The data in `result/` is the work of Arphic Technology, by way of Shaunak Kishore, and is under the [Arphic Public License](https://spdx.org/licenses/Arphic-1999.html). `result/NOTICE.md` names the license of each file. Only the code is under [MIT](types/LICENSE-MIT) or [Apache-2.0](types/LICENSE-APACHE), at your option. [`REUSE.toml`](REUSE.toml) states the license of every file.
