> **The `exclude` line, the paragraph below the TOML and the record bullet on generated files are replaced by [this comment](https://github.com/kalonji-tools/purba/issues/251#issuecomment-5971019341).**

## Task

**Make `typos` write its fix in every file except a generated one.**
Files: `prek.toml`, `docs/decisions/a-gate-owns-the-mechanical.md`

This replaces [Fix spelling mechanically in Markdown](https://github.com/kalonji-tools/purba/issues/219). That issue wrote fixes in Markdown alone, and the owner widened it in [review of #250](https://github.com/kalonji-tools/purba/pull/250#discussion_r4173834188). A re-scope may only narrow, so the wider question is a new issue.

In `prek.toml`, the two typos hooks on #250 become one:

```toml
[[repos.hooks]]
id = "typos"
name = "typos --write-changes"
language = "system"
entry = "mise x -- typos --write-changes"
exclude = '^(CHANGELOG\.md|Cargo\.lock|mise\.lock)$'
stages = ["pre-commit"]
```

`.gitattributes` names `Cargo.lock` and `mise.lock` as generated. `CHANGELOG.md` is generated once git-cliff writes it. A comment above the hook says why it excludes them.

In the record:

- The Decision Outcome's exception names `shellcheck` alone. The owner writes it.
- A Downside names the cost the owner accepted. On [the prototype](https://github.com/kalonji-tools/purba/blob/0d0536f89e7e04bd8bee753696717d0832b6fc5e/prototype/README.md), in trees that already spell-check, 12 of 19 rewrites in code hit a misspelling a test makes on purpose. The commit stops, so the writer sees each one in the diff.
- The Downside that says generated files are named in two files now names three: `.gitattributes`, `.editorconfig` and `prek.toml`.

**Done when** each of these runs as stated:

- A commit that stages a `.md` file holding `recieve` stops, the file then holds `receive`, and the next commit passes.
- A commit that stages a `.sh` file holding `recieve` stops, the file then holds `receive`, and the next commit passes.
- A commit that stages `CHANGELOG.md`, `Cargo.lock` or `mise.lock` holding `recieve` leaves the file unchanged.
- `mise run records` passes on the rewritten record.

## Out of scope

- **A typos configuration file.** prek's `exclude` keeps the generated files from typos, so typos stays unconfigured, as the record states.
- **A markdown linter and Harper.** Both were refused on [#219](https://github.com/kalonji-tools/purba/issues/219), on the prototype's measurements.

Assisted-by: Claude:claude-opus-5-5

