## Resolution

A command's name is `<verb>:<subject>`. The verb names what the command does to your tree, and a bare verb runs every command under it. The person agreed each answer below on 2026-10-07.

### The scheme

| decision | answer |
|---|---|
| which part comes first | **the verb.** A subject-first scheme needs an invented `repo:` group for 7 checks that cover the whole repository, and `depends = ["lint:*"]` only works on a prefix |
| what each verb promises | `fmt:` rewrites a file. `lint:` reads files and refuses, and never runs the code under test. `test:` runs code and refuses on a failure |
| what follows the colon | **the subject, with the same word under every verb**: `rust`, `shell`, `cargo-scripts`. A check that reads the whole repository keeps the name of its rule: `licences`, `links`, `manifests`, `placement`, `readers`, `records`, `style` |
| what a bare verb is | a group: `fmt` = `fmt:*`, `lint` = `lint:*`, `test` = `test:*`. `check` = `lint` + `test`. `build` stays bare, because it is the only build command |
| the order in `.config/tasks.toml` | A→Z, the order `mise tasks ls` prints |
| the hidden commands | `sign-off` and `apply-fork` stay outside the scheme. `mise tasks ls` never shows them |

### Each command

| today | becomes |
|---|---|
| `clippy`, `doc`, and the `cargo fmt --check` half of `fmt:check` | `lint:rust` |
| the `shfmt --diff` half of `fmt:check` | joins `lint:shell` |
| `fmt`, which runs `cargo fmt` itself | `fmt:rust`, plus `fmt` = `fmt:*` |
| `records` | `lint:records` |
| `test:scripts` | `test:shell` |
| `quality` | `lint` = `lint:*`. CI's job keeps the name `Quality`, so `protect-main` does not change |
| none | `test` = `test:*` |
| `check` | `check` = `lint` + `test` |
| every other visible command | unchanged |

The roster `mise tasks ls` prints afterwards, once [Run the doctests once](https://github.com/kalonji-tools/purba/issues/344) removes `test:doc`:

```
build   check
fmt     fmt:cargo-scripts   fmt:rust   fmt:shell
lint    lint:cargo-scripts  lint:licences  lint:links  lint:manifests  lint:placement
        lint:readers  lint:records  lint:rust  lint:shell  lint:style
test    test:cargo-scripts  test:rust  test:shell
```

### Costs the person accepted

- `mise run lint` includes `lint:cargo-scripts`. In CI that step took 0 to 1 s with the cache warm, and 15 to 23 s cold, over the last 60 Scripts runs. The Quality job already restores the same `target/scripts` cache, because `lint:records` runs a cargo script. A contributor's first local run pays the cold build, which only `check` paid until now.
- The comment *"A script changes far less often than `src/`, so `quality` does not run this"* in `.config/tasks.toml` goes, because the measurement above contradicts it.
- A merged command such as `lint:rust` stops at its first failure. A clippy refusal hides a doc refusal until clippy passes.

### Facts measured for this decision

- `mise tasks ls` sorts by name, A→Z, whatever order the file uses. `depends = ["lint:*"]` runs every `lint:` command. Both were measured on mise 2026.8.6 against a throwaway `mise.toml`.
- `protect-main` requires the checks `Quality`, `Build` and `Sign-off`. Those are job names, so a rename does not touch the ruleset.

### What this unblocks

- [Rename each command and change each citation of its old name](https://github.com/kalonji-tools/purba/issues/342) applies the table above. Its pull request also adds **Command** to `CONTEXT.md`, because this map uses that word to keep it apart from *task*.
- A new issue, "Refuse a citation of a command that does not exist", graduates from the map's fog. The scheme it waited on now exists.
