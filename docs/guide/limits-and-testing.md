# Limits and what has been tested

Read this before you rely on `pdx-ws` for a mod: what it cannot do, and what has been tried on real Steam.

## What `pdx-ws` cannot do

| Limit | What to do |
| --- | --- |
| `steamcmd` mode does not set tags or other languages. steamcmd has no key for either, so CI leaves them as they are on Steam. `publish` warns about skipped localized titles and descriptions (`localized-client-only`), but not about changed tags. | After you change the descriptor's tags or a text in another language, run `pdx-ws publish --mode client`. |
| `steamcmd` mode does not run on macOS. | Use Linux or Windows. |
| The checksum check covers EU4 only, with rules verified on 1.37.5. Other games show "the checksum check is not available". A newer EU4 version gets the newest rules, and the plan says so. | See [The checksum warning](checksum.md). |
| Only EU4 mods have been published. Hearts of Iron IV, Stellaris, Imperator: Rome, Crusader Kings III, Victoria 3 and Europa Universalis V have profiles built from the games' documented file formats. | Read the output of `pdx-ws plan` before the first publish of another game's mod. |

## What was tested on real Steam

| Part | Setup | What was checked | Result | When, source |
| --- | --- | --- | --- | --- |
| `steamcmd` mode | GitHub Actions, Ubuntu and Windows | The `e2e` workflow updates a test item, downloads it again and compares the files with the published copy. | The run fails when the downloaded item does not match. | Before every release, [`e2e.yml`](../../.github/workflows/e2e.yml) |
| `steamcmd` mode | GitHub Actions | Four EU4 mods of Happy Dwarf Team publish their releases. | In use. | Every release of those mods |
| Steam session | Fresh Ubuntu runner | A session exported on 2026-10-20 logs in again. | Logged in after 15 days, no Steam Guard prompt. Longer periods are unmeasured. | 2026-11-04, [#22](https://github.com/happy-dwarf-team/paradox-workshop-publish/issues/22) |
| `client` mode, `pdx-ws init` | Windows, by hand | Creating items; updating EU4 mods with Simplified and Traditional Chinese titles and descriptions. | Works. Linux and macOS not tried. | [#72](https://github.com/happy-dwarf-team/paradox-workshop-publish/pull/72) |
| `client_content = false` | Windows, by hand | One texts-only publish of the E2E test item. | Content, *Updated* date and change notes stayed as they were. | 2026-12-02, [#81](https://github.com/happy-dwarf-team/paradox-workshop-publish/pull/81) |

## What was tested without Steam

| Part | How |
| --- | --- |
| `client` mode, `pdx-ws init`, `client_content = false` | A fake `ISteamUGC`, on every pull request. |
| `--allow-create` | A fake steamcmd that replays steamcmd's real output. |
| Several mods in one repository | Fixture mods only. Each of our repositories publishes one mod. |
| `hoi4`, `stellaris`, `imperator`, `ck3` | The configuration and descriptor are read. Nothing has been published. |
| `vic3`, `eu5` | Fixture mods with `.metadata/metadata.json`. Nothing has been published. |
| Release archives | Each release runs the action from its archives as a dry run on Linux, Windows and macOS. |

## What was not tested

- The [self-hosted runner recipe](self-hosted-client-mode.md): we have not run it.
