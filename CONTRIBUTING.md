# Contributing to paradox-workshop-publish

Pull requests, titles and the Evidence section follow the team's
[default guide](https://github.com/happy-dwarf-team/.github/blob/main/CONTRIBUTING.md). This file adds what is
specific to `pdx-ws`.

## Where the design is

- [v1 specification](docs/spec/v1.md): the design and the implementation sequence.
- [docs/adr/](docs/adr/): the decisions.
- [Planning map](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues?q=label%3Awayfinder%3Amap) and its
  tickets: the reasoning.
- [GLOSSARY.md](GLOSSARY.md): the terms this project uses.

## Building and testing

The `pdx-ws` CLI is a Rust workspace. `rust-toolchain.toml` pins the toolchain.

```sh
git clone https://github.com/happy-dwarf-team/paradox-workshop-publish
cd paradox-workshop-publish
cargo build --release --locked
```

The binary is `target/release/pdx-ws` (`pdx-ws.exe` on Windows).

`client` mode and `pdx-ws init` also need the Steamworks `steam_api` library next to the binary:

| System | File |
| --- | --- |
| Windows | `steam_api64.dll` |
| Linux | `libsteam_api.so` |

The build copies it into `target/release/build/steamworks-sys-*/out/`. On Windows the other commands run without it.

Run these checks before every push. CI runs them on Linux and Windows:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Which workflows reach Steam

| Workflow | Sends to Steam |
| --- | --- |
| `ci`, `action` (on pull requests and `main`) | Nothing. The `action` workflow runs the GitHub Action from the checkout as a dry run on fixture mods. |
| `e2e` | Updates the E2E test item. Every job waits for a reviewer of the `steam-workshop-e2e` environment. The `release` workflow starts it on the release-please pull request; it can also be run by hand. |

## Releases

- release-please manages versions and the changelog from the
  [Conventional Commits](https://www.conventionalcommits.org/) in pull request titles.
- [cargo-dist](https://axodotdev.github.io/cargo-dist/) builds the release archives, configured in
  `dist-workspace.toml`. `dist plan` lists them.
- The `release` workflow builds them for each release and attaches them to the GitHub release, with their SHA-256 sums
  (`SHA256SUMS.txt`) and build attestations.
