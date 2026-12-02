# Description and change notes

## The description

The Workshop description comes from the file that `description` names in `workshop.toml`:

```toml
[[mod]]
game = "eu4"
description = "workshop/description.md"
```

- **`.md`** files are converted from Markdown to Steam BBCode.
- **`.bbcode`** files are sent as they are.

**Without `description`, publishing never touches the Workshop description**, so you can keep editing it on Steam. **With it, every publish replaces the description** with the file's content: the repository becomes the source, and edits made on Steam are lost at the next release. `pdx-ws plan` and the action's summary say so and show the BBCode that will be sent.

Steam takes at most 8000 bytes, which `pdx-ws` checks after the conversion. Accented letters and other non-ASCII characters take more than one byte each.

## Markdown that converts

| Markdown | BBCode |
| --- | --- |
| `# Title`, `## Part`, `### Section` | `[h1]`, `[h2]`, `[h3]` |
| `**bold**`, `*italic*`, `~~struck~~` | `[b]`, `[i]`, `[strike]` |
| `[text](https://…)`, `<https://…>` | `[url=…]text[/url]` |
| `- item` / `1. item` | `[list]` / `[olist]` with `[*]` |
| `> quote` | `[quote]` |
| fenced or indented code blocks | `[code]` |
| `---` | `[hr][/hr]` |
| tables | `[table]` with `[th]` and `[td]` |
| `![alt](https://…/image.png)` | `[img]` |

Some constructs are handled specially:

- **Inline `code`** becomes plain text, because Steam has no inline code style.
- **Line breaks are kept.** A new line inside a paragraph stays a new line on Steam, as GitHub shows it in comments, so a list of credits written one per line keeps one per line. A blank line starts a new paragraph. To join lines into one on Steam, write them on one line.
- **Spacing between blocks** follows the team's hand-written Workshop pages, because Steam already puts space around headings, lists and images:
  - a heading is followed by a single new line, so its text or list starts right under it;
  - an image on its own line (e.g. a divider) has a single new line on both sides;
  - a list has a single new line before and after it;
  - a heading that follows text or a list gets a blank line before it, as between FAQ entries;
  - paragraphs, quotes, code blocks, tables and rules are separated by a blank line.

  In Markdown, keep the usual blank lines between blocks; the converter decides the spacing on Steam.
- **Text with `[`** goes in `[noparse]`, so Steam does not read it as a tag.
- **HTML comments** (`<!-- … -->`) are dropped.
- **Straight double quotes** (`"`) change on the way:
  - In `steamcmd` mode they become typographic ones: `"Start-up only"` reaches Steam as `“Start-up only”`. This also applies in code blocks, `.bbcode` files and the title. steamcmd reads the description and change note from a file that has no way to write a `"` inside a value.
  - In `client` mode they are sent unchanged.
  - In link and image URLs, `"` becomes `%22` in both modes.

Anything Steam cannot show is an error that names the file and line, so you find out before the release, not after:

- raw HTML;
- footnotes;
- `####` and deeper headings;
- images with a relative path. Steam cannot show files from your repository, so upload the image somewhere and link its `https://` URL.

## Other languages

Steam keeps a title and a description per language and shows each player the one in their Steam client's language, else the English one. The descriptor's `name` and the `description` file are the English texts. Others go next to them:

- **Descriptions:** a file named like `description`, with a Steam language code before the extension. Beside `workshop/description.md`, the file `workshop/description.schinese.md` is the Simplified Chinese description, and `workshop/description.japanese.bbcode` the Japanese one. Each is converted and limited to 8000 bytes like the English description (a Chinese, Japanese or Korean character takes 3 bytes). Without `description`, no such file is read.
- **Titles:** the `titles` table of the mod in `workshop.toml`:

  ```toml
  [[mod]]
  game = "eu4"
  description = "workshop/description.md"
  titles = { schinese = "统一码补丁", tchinese = "統一碼補丁" }
  ```

A language with only a title gets the English description, and one with only a description gets the English title, so no language is left with an empty field.

The codes are Steam's API language codes: `schinese` (Simplified Chinese), `tchinese` (Traditional Chinese), `japanese`, `koreana` (Korean), `brazilian` (Portuguese, Brazil), `latam` (Spanish, Latin America), `spanish`, `french`, `german`, `polish`, `russian` and the rest of [Steam's supported languages](https://partner.steamgames.com/doc/store/localization/languages).

These are errors that name the file:

- an unknown code, with a hint for common mistakes such as `chinese` or `korean`;
- `english`, which the descriptor and `description` already give;
- two files for one language.

`pdx-ws plan` lists each language with its title and the BBCode of its description.

**Only `client` mode sends other languages.** steamcmd has no way to name the language of a title or description. So `steamcmd` mode publishes the English texts, leaves the other languages as they are on Steam, and warns.

- Send them with `pdx-ws publish --mode client` on your computer, or with `pdx-ws init` when you create the item.
- A release in CI does not undo them: the English update leaves the other languages alone.
- Publish in `client` mode again when you change a localized file or title.

Steam keeps a language's last text when you delete its file or title. To retire a language, change its text before you delete the file, for example to the English one.

## The change note

Each publish attaches a change note, shown on the item's *Change Notes* page. `pdx-ws` takes the first of:

1. **An explicit note:** `--change-note` on the CLI, or the action's `change-note` input. An empty value counts as not given, so an empty release body falls through to the next source.
2. **The changelog section for the descriptor's `version`**, when `changelog` is set. These headings are recognised, and a leading `v` is ignored:
   - release-please: `## [1.2.0](https://…) (2026-10-20)` or `## 1.2.0 (2026-10-20)`;
   - Keep a Changelog: `## [1.2.0] - 2026-10-20`.

   The section runs to the next heading of the same level. If the changelog has no section for that version, the plan fails (exit 2) instead of publishing a wrong note. The same happens when the section is empty, or when the descriptor has no `version`.
3. **`Version <version>`.** In GitHub Actions a link to the commit is added.

All three go through the same Markdown converter, with the same errors.

### Notes for players

Change notes are read by players, so the explicit note and the changelog section are tidied after conversion. release-please's release notes become a short note:

| release-please writes | Steam shows |
| --- | --- |
| `## [0.9.0](…/compare/v0.8.0...v0.9.0) (2026-10-21)` | **Version 0.9.0** (Steam already shows the date) |
| `### Features` / `### Bug Fixes` / `### Performance Improvements` | **New** / **Fixes** / **Faster**; other headings become bold lines with their own name |
| `* publish the mod ([#32](…)) ([e7280ef](…))` | • Publish the mod (no pull request, issue or commit links; the first letter is capitalised, after a `**scope:**` if there is one) |

A changelog section, whose version heading is not part of it, gets **Version x.y.z** as its first line. A hand-written note without headings, lists or references passes through unchanged; ordinary links stay.

**Lists become plain lines.** Each item starts with `• ` (`1. `, `2. `, … in a numbered list), and text after a list gets a blank line. Steam puts the whole change note in one paragraph with a background, and a `[list]` cannot sit inside a paragraph: the items would fall outside the note's box and leave an empty box below it. Descriptions keep `[list]`, because Steam shows them without that paragraph.

### When Steam keeps the old version

Steam records a change note only with a new version of the content. If the published copy is byte for byte what the item already has (for example a release that changed only files `pdx-ws` leaves out, or a first publish of what the launcher uploaded before), Steam keeps the current version: the item's update date stays and the change note is dropped. steamcmd still prints `Success`.

`pdx-ws` reads this from steamcmd's logs (`No content change detected`) and reports the mod as **`unchanged`** instead of `published`, with a warning; the action adds a warning annotation. The run still succeeds, because nothing went wrong. To publish a new version, change a file of the mod.

### Release body or changelog?

- **Release body:** if you write release notes on GitHub, pass them with `change-note: ${{ github.event.release.body }}`. GitHub's generated release notes start with an HTML comment, which is dropped.
- **Changelog:** if release-please or a hand-kept `CHANGELOG.md` already holds the notes, leave `change-note` empty and set `changelog`.
