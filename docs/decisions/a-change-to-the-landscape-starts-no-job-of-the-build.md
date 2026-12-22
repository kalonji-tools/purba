# A change to the landscape starts no job of the build

## Context and Problem Statement

`PARTS` in `purba-errors` lists the parts, so that a panic names the part whose source holds it.
The test `each_part_names_itself` compared `PARTS` with the parts that [the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) names.
That test read `LANDSCAPE.md`, so `.config/gates` marked the file `build`.
A pull request that changed only the docs and the landscape then started the jobs `rust` and `wheel` on each push.

| fact | source |
|---|---|
| a panic names a part only when `PARTS` holds that part | [`panic.rs` L100-L121](https://github.com/kalonji-tools/purba/blob/95da20f6/crates/errors/src/panic.rs#L100-L121) |
| `each_part_names_itself` compared `PARTS` with the `- **<part>.**` lines of the landscape | [`panic.rs` L168-L183](https://github.com/kalonji-tools/purba/blob/95da20f6/crates/errors/src/panic.rs#L168-L183) |
| `.config/gates` marked `/LANDSCAPE.md` `build` | [`.config/gates` L51](https://github.com/kalonji-tools/purba/blob/95da20f6/.config/gates#L51) |
| the only job of the build that read `LANDSCAPE.md` was `rust`, through `each_part_names_itself`; `wheel` read nothing of it | [`panic.rs` L166-L191](https://github.com/kalonji-tools/purba/blob/95da20f6/crates/errors/src/panic.rs#L166-L191), [issuecomment-7697825099.md L76-L81](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/issuecomment-7697825099.md) |
| a run of the build held 2 jobs of `rust` and 6 of `wheel` | [`ci.yml` L271-L316](https://github.com/kalonji-tools/purba/blob/6c672882/.github/workflows/ci.yml#L271-L316) |
| from `7eff5bee` to `95da20f6`, 5 of the 12 commits that changed `LANDSCAPE.md` started the build only through it: 23 runs, 178 jobs of `rust` and `wheel`, 563 minutes of runners | [issuecomment-7697825099.md L86, L100-L101, L110](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/issuecomment-7697825099.md) |
| 2 of those 12 commits changed the list of parts, and each also changed a path under `crates/` | [issuecomment-7697825099.md L110](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/issuecomment-7697825099.md) |
| `lint:wiring` read `LANDSCAPE.md` in the lane `rust`, and did not read `PARTS` | [`check-wiring.sh` L28-L31](https://github.com/kalonji-tools/purba/blob/95da20f6/scripts/check-wiring.sh#L28-L31), [`.config/lanes` L10](https://github.com/kalonji-tools/purba/blob/95da20f6/.config/lanes#L10), [issuecomment-7697825099.md L19-L20, L82-L83](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/issuecomment-7697825099.md) |
| `lint:gates` refuses a path that has no state for an attribute, and `.config/gates` held 41 lines of paths | [`check-gates.sh` L40-L50](https://github.com/kalonji-tools/purba/blob/95da20f6/scripts/check-gates.sh#L40-L50), [issuecomment-7697825099.md L22-L23, L84-L85](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/issuecomment-7697825099.md) |

## Considered Options

- **The check stays in `cargo test`, and a change to the landscape starts `rust` and `wheel`.** A pull request that changes only the docs and the landscape starts each job of the build on each push.
- **The check stays in `cargo test`, and a change to the landscape starts only `rust`.** It needs a new attribute in `.config/gates`, so each line of the file gains a state of it. Such a pull request still starts the jobs of `rust` on each push.
- **No check compares the landscape with `PARTS`.** No check then sees a part that `PARTS` renames and the landscape does not.

## Decision Outcome

**Reach:** `/.config/gates` `/.config/lanes` `/LANDSCAPE.md` `crates/errors/src/panic.rs` `scripts/check-wiring.sh` `scripts/test/check-wiring.bats`

**Area:** tooling

**A change to the landscape starts no job of the build, because `lint:wiring` compares the parts of the landscape with `PARTS`.**
Of the options that keep a check, only this one starts no job of the build on a change to the landscape alone.

- **`lint:wiring` refuses a part that the landscape names and `PARTS` does not hold, and a name that `PARTS` holds and the landscape does not name.** It reads the `- **<part>.**` lines of "The parts and their dependencies", and `PARTS` in `crates/errors/src/panic.rs`. It runs in the lane `rust`, which a change to `/LANDSCAPE.md` or to `crates/**` starts.
- **`each_part_names_itself` checks only that each name of `PARTS` is a part, and reads no file.**
- **`.config/gates` marks `/LANDSCAPE.md` `-build`.**

[Each part is a crate](each-part-is-a-crate.md#decision-outcome) holds the rest of what `lint:wiring` refuses.

**Downside:**

- **A shell script reads a list in the Rust source as text.** It takes each text in double quotes from the line that starts `const PARTS: ` to the first `];`. A new form of `PARTS`, or a move of it out of `panic.rs`, stops `lint:wiring` until the script follows. A comment inside the list that quotes a word adds that word as a name.

## Confirmation

`mise run lint:wiring` refuses a part that the landscape names and `PARTS` does not hold, and a name that `PARTS` holds and the landscape does not name.
It exits 2 when it cannot read `PARTS`.
`mise run test:shell` runs `scripts/test/check-wiring.bats`, which has a test for each.

[Must a change to LANDSCAPE.md start the jobs rust and wheel?](https://github.com/kalonji-tools/purba/issues/1452)

## Evidence

- **[landscape-facts-probe](../evidence/a-change-to-the-landscape-starts-no-job-of-the-build/landscape-facts-probe/).** The agent's probe of the facts of this record, on the pull request [feat(scripts): compare PARTS with the landscape in lint:wiring](https://github.com/kalonji-tools/purba/pull/1531), as it read on 2026-12-14. It ran each command at `95da20f6`.
