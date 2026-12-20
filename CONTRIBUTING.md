# Contributing

A contribution comes in under the license of the files it changes, as [`REUSE.toml`](REUSE.toml) states it.
There is nothing to sign.

## Data

The strokes are Arphic's outlines by way of Make Me a Hanzi, under the Arphic Public License.
A correction of an outline or a stroke order comes in under the same license.
A correction that holds for Make Me a Hanzi is best made there, at <https://github.com/skishore/makemeahanzi>, and comes in with its next commit:
[`docs/BUILD.md`](docs/BUILD.md) says how.

## Code

The code is under MIT OR Apache-2.0, at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Checks

Run the hooks before you open a pull request:

```sh
nix develop -c prek run --all-files
nix flake check
```
