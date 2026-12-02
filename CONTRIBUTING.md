# Contributing to paradox-workshop-publish

Pull requests, titles and the Evidence section follow the team's
[default guide](https://github.com/happy-dwarf-team/.github/blob/main/CONTRIBUTING.md). This file adds what is
specific to `pdx-ws`.

## Design

The design and the implementation sequence are in the [v1 specification](docs/spec/v1.md), the decisions in
[docs/adr/](docs/adr/), and the reasoning in the
[planning map](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues?q=label%3Awayfinder%3Amap) and its
tickets. [GLOSSARY.md](GLOSSARY.md) has the terms this project uses.

## Building and testing

The `pdx-ws` CLI is a Rust workspace; `rust-toolchain.toml` pins the toolchain. To build it:

```sh
git clone https://github.com/happy-dwarf-team/paradox-workshop-publish
cd paradox-workshop-publish
cargo build --release --locked
```

The binary is `target/release/pdx-ws` (`pdx-ws.exe` on Windows). `client` mode and `pdx-ws init` also need the
Steamworks `steam_api` library next to it (`steam_api64.dll` on Windows, `libsteam_api.so` on Linux); the build copies
it into `target/release/build/steamworks-sys-*/out/`. On Windows the other commands run without it.

Run the checks before every push. CI runs them on Linux and Windows:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The `action` workflow runs the GitHub Action from the checkout as a dry run on fixture mods; it sends nothing to
Steam.

## Releases

Release archives are configured for [cargo-dist](https://axodotdev.github.io/cargo-dist/) in `dist-workspace.toml`
(`dist plan` lists them). The `release` workflow builds them for each release and attaches them to the GitHub release
with their SHA-256 sums (`SHA256SUMS.txt`) and build attestations. Versions and the changelog are managed by
release-please from [Conventional Commits](https://www.conventionalcommits.org/) in pull request titles.
