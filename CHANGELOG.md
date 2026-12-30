# Changelog

## [1.1.2](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v1.1.1...v1.1.2) (2026-12-30)


### Bug Fixes

* **release:** unpack the Windows archive without unzip ([#88](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/88)) ([38a41bc](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/38a41bcc5c23ef983488e02856b81c07310fe13e))

## [1.1.1](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v1.1.0...v1.1.1) (2026-12-08)


### Build

* bump the cargo group across 1 directory with 6 updates ([#79](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/79)) ([a55f9b0](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/a55f9b04f999db80c9838782f8b211fd1a8170b0))

## [1.1.0](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v1.0.0...v1.1.0) (2026-12-02)


### Features

* client_content = false keeps client-mode publishes to texts ([#81](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/81)) ([e1edf73](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/e1edf734ca72a56c634981ec058a51d64cc36741))

## [1.0.0](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.3.0...v1.0.0) (2026-11-04)


### ⚠ BREAKING CHANGES

* the action output `plan-json` is now `plan-path`, `pdx-ws session export --stdout` is now `--show`, and the warning code `checksum` is now `checksum-change`.

### Features

* freeze the 1.0 interface ([#73](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/73)) ([e32ae72](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/e32ae72f1721b9db35558fbe073f768cdfd4a6a9))


### Bug Fixes

* keep the Workshop agreement notice when a later step fails ([#75](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/75)) ([442c2d2](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/442c2d24b59942c12753c5e6ac6897229a038a1a))

## [0.3.0](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.2.3...v0.3.0) (2026-11-02)


### Features

* localized titles and descriptions in client mode ([#68](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/68)) ([5962227](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/59622270aa4f53e269494e9c2a5176505a10f336))

## [0.2.3](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.2.2...v0.2.3) (2026-11-02)


### Build

* bump the cargo group with 4 updates ([#64](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/64)) ([199d407](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/199d407caef722e0e0e6d7dc294ae9f14697ad60))

## [0.2.2](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.2.1...v0.2.2) (2026-10-28)


### Bug Fixes

* write values steamcmd can read back into the item VDF ([#58](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/58)) ([cf46121](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/cf46121f52becd6fbb3ba1e00f407eb1a7c36623))

## [0.2.1](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.2.0...v0.2.1) (2026-10-26)


### Bug Fixes

* keep change-note lists inside Steam's note box ([#55](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/55)) ([837d3f1](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/837d3f1bc2dc05b1127e73157c32b8cdb86f0bb9))

## [0.2.0](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.1.3...v0.2.0) (2026-10-21)


### Features

* turn release-please notes into player-friendly change notes ([#47](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/47)) ([04021e5](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/04021e54a9064ad69946128bc5cf544c8280ca8a))

## [0.1.3](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.1.2...v0.1.3) (2026-10-21)


### Bug Fixes

* space BBCode blocks like the team's hand-written Workshop pages ([#45](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/45)) ([9a9693e](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/9a9693e6ed7204fa6d324761955b54b41668727a))

## [0.1.2](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.1.1...v0.1.2) (2026-10-21)


### Bug Fixes

* keep line breaks inside Markdown paragraphs in the BBCode ([#42](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/42)) ([284615c](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/284615c092a220b085c22dba75e70073e3d94530))

## [0.1.1](https://github.com/happy-dwarf-team/paradox-workshop-publish/compare/v0.1.0...v0.1.1) (2026-10-20)


### Bug Fixes

* report unchanged when Steam keeps the item's current version ([#40](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/40)) ([87c41cc](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/87c41cc472bbb181ea6086ab207a0ecc71710ed5)), closes [#39](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/39)

## 0.1.0 (2026-10-20)


### Features

* add client mode on steamworks-rs with pdx-ws init ([#36](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/36)) ([fb05be4](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/fb05be48555d94560b92ad5a1e7ff9bd1dc3ca2d))
* add pdx-ws session export ([#33](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/33)) ([ff5e9c3](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/ff5e9c3dc36bfb5190d04531a71ef5c917d88f4c))
* add the EU4 checksum rules and the checksum warning ([#29](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/29)) ([d8a2113](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/d8a2113393c5710d788e8a813f5af1460ec50dca))
* add the GitHub Action ([#34](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/34)) ([c8dbbcd](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/c8dbbcd6ae5f30662e8fcaa05ca82d24f74cc947))
* add the pdx-ws workspace skeleton, CI and release config ([#25](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/25)) ([beefd7e](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/beefd7e593ff0731e2e960234dd837125f016f9e))
* compute the publish plan and the published copy, and add pdx-ws plan ([#28](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/28)) ([67301d2](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/67301d2a9f7fe8f572ca9b5371e249f2c16ed4cd))
* convert descriptions and change notes from Markdown to Steam BBCode ([#30](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/30)) ([cb4015e](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/cb4015e09f4170970b3670c5034b399c813884d4))
* publish every selected mod and report a result per mod ([#32](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/32)) ([7dac4f5](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/7dac4f5dacb48149e8adb64eb5b563e5f294d3e8))
* publish through steamcmd with a Steam session from the environment ([#31](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/31)) ([2e2c9bd](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/2e2c9bdc4b0bcb4cd6fe2cd7deb0d4f4f7d48f22))
* read workshop.toml, game profiles and mod descriptors ([#26](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/26)) ([b520a1a](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/b520a1a1ed509c75b5cd46a6deefdc06b288e9c6))


### Build

* release archives with steam_api, attestations and an E2E workflow ([#37](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/37)) ([3a1f7bd](https://github.com/happy-dwarf-team/paradox-workshop-publish/commit/3a1f7bd99759b92ae7a39f792ed64c73cc983a86))
