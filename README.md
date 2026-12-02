# paradox-workshop-publish

[![ci](https://github.com/happy-dwarf-team/paradox-workshop-publish/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/happy-dwarf-team/paradox-workshop-publish/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/happy-dwarf-team/paradox-workshop-publish)](https://github.com/happy-dwarf-team/paradox-workshop-publish/releases/latest)
[![License: MIT](https://img.shields.io/github/license/happy-dwarf-team/paradox-workshop-publish)](LICENSE)

Publish Paradox Interactive game mods to the Steam Workshop from GitHub Actions or from your own computer. `pdx-ws` reads the game's own mod descriptor (`descriptor.mod` or `.metadata/metadata.json`) instead of a hand-written upload file. It also:

- uploads a cleaned copy of the mod, without `.git`, workflows or local descriptor paths;
- converts a Markdown description and change note to Steam BBCode;
- sets titles and descriptions in other Steam languages, such as Chinese, Japanese or Korean;
- warns before a release that would cost EU4 players their achievements.

Supported games: Europa Universalis IV, Hearts of Iron IV, Stellaris, Imperator: Rome, Crusader Kings III, Victoria 3 and Europa Universalis V. Only EU4 mods have been published with it so far.

**Setup, reference and examples: the [user guide](docs/guide/README.md).**

## Two modes

| Mode | Reaches Steam through | Runs on | Sets tags and other languages |
| --- | --- | --- | --- |
| `steamcmd` | a saved *Steam session* | GitHub-hosted runners, any CI (not macOS) | No |
| `client` | the Steam client you are logged in to | your computer, a self-hosted runner | Yes |

You create the Workshop item once with `pdx-ws init` in `client` mode. After that, CI publishes every release in `steamcmd` mode.

## Install

- **On your computer:** download `pdx-ws` from the [releases](https://github.com/happy-dwarf-team/paradox-workshop-publish/releases) and keep the `steam_api` library in the archive next to it.
- **In GitHub Actions:** `uses: happy-dwarf-team/paradox-workshop-publish@v1`.

`workshop.toml`, the CLI, `--json` and the action are [stable across 1.x](docs/guide/compatibility.md).

## Quick start

1. Put a `workshop.toml` next to the mod and check what would be published (`pdx-ws plan` sends nothing):

   ```toml
   schema = 1

   [[mod]]
   game = "eu4"
   ```

2. With Steam running, create the Workshop item: `pdx-ws init`. Commit the item ID it writes into the descriptor.
3. Save a Steam session as a secret of a `steam-workshop` environment:

   ```sh
   pdx-ws session export --user my_steam_name | gh secret set STEAM_SESSION --env steam-workshop
   gh secret set STEAM_USERNAME --env steam-workshop --body my_steam_name
   ```

4. Copy [`publish-on-release.yml`](docs/examples/publish-on-release.yml) to `.github/workflows/`. Every GitHub release you publish now goes to the Workshop.

[First-time setup](docs/guide/setup.md) explains each step, and [Security](docs/guide/security.md) says what the Steam session can do and how to revoke it.

## Limits

- Tags and other languages are set only in `client` mode; run `pdx-ws publish --mode client` after you change them.
- The achievements (checksum) warning covers EU4 only.
- [Limits and what has been tested](docs/guide/limits-and-testing.md) has the details.

## Development

The `pdx-ws` CLI is a Rust workspace (`rust-toolchain.toml` pins the toolchain). Build it and run the checks CI runs on Linux and Windows:

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

[CONTRIBUTING.md](CONTRIBUTING.md) covers the `steam_api` library, release archives and pull requests; the design is in the [v1 specification](docs/spec/v1.md), the terms in [GLOSSARY.md](GLOSSARY.md).

## License

MIT, see [LICENSE](LICENSE). paradox-workshop-publish is an unofficial community project, not affiliated with or endorsed by Paradox Interactive.
