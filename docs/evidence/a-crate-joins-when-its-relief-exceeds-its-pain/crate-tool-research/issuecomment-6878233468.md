## Resolved

[`research/crate-gate-tools.md`](https://github.com/kalonji-tools/purba/blob/4ee6e4924ecb2c293141e1015812afe642cec6fd/research/crate-gate-tools.md) holds the answer. It surveys the tools for each criterion of [What must a crate meet to become a dependency of purba, and what threshold must it reach?](https://github.com/kalonji-tools/purba/issues/959#issuecomment-6874200802) and of [Where is a waiver recorded, and when does a waiver change the algorithm that decides whether a crate joins?](https://github.com/kalonji-tools/purba/issues/969#issuecomment-6877037346). It picks no tool and recommends none.

```
 four checks                         nine inputs
 known advisory  ── cargo-deny ✓     blast area, upkeep, maintainers,   ── a number
 licence         ── cargo-deny ✓     upstream review, unsafe, API churn    a script maps
 source          ── cargo-deny ✓     tests, owner in purba               ── part of the level
 trust           ── half: notice     relief                              ── a person
                    half: a person
```

**Three checks have a tool that gives the verdict.** `cargo-deny` gives known advisory, licence and source, and purba already pins it. `.config/tasks.toml` runs only `cargo-deny check licenses`. For known advisory, a person must first fix which categories of advisory count: `cargo-deny` refuses an unmaintained crate, and `cargo-audit` only warns.

**The crates of `scripts/check-prose` reach no gate because no task checks them.** `cargo-deny --manifest-path` refuses a cargo script, but `cargo-deny --metadata-path` reads the output of `cargo -Zscript metadata` and checks the script's graph. On `2790c1e` it finds the two failures that [`scripts/check-prose/Cargo.lock` locks pulldown-cmark 0.13.4, which two advisories name](https://github.com/kalonji-tools/purba/issues/970) and [Take harper-core and harper-pos-utils from crates.io, not from a git tag](https://github.com/kalonji-tools/purba/issues/972) already hold.

**No input has a tool that gives its level with no mapping.** For six inputs a tool gives a number, and a script must map it to the level. Each number differs from the spec's wording somewhere. `unsafe` comes closest: rustc's `unsafe_code` lint and clippy's `undocumented_unsafe_blocks` lint, forced onto dependencies, read exactly what purba compiles. A crate with only `#[no_mangle]`, or only an undocumented `unsafe impl`, maps to a level the spec does not give.

**Relief, and whether a crate is the project meant, get nothing from any tool surveyed.** Tests and owner in purba get part of their level: Scorecard's `CI-Tests` reads CI only, so it cannot tell "tests, and no CI" from "no tests".

**A script could decide each of the three waiver refusals** from `.config/crates.toml` and the output of the check tools. `cargo-deny`'s `unused-ignored-advisory = "deny"` has a form of the first one, but its lists cover the whole graph, not one crate.

### Red-team

An agent that wrote none of the file checked it. 51 quotes were read again against their sources: one dropped a word, and 5 had a wrong link or anchor. 13 of 14 probes reproduced. Two claims were false: the file said `cargo-deny` cannot check a cargo script, and that `osv-scanner` reports fewer advisories than `cargo-audit` (two runs gave the same 32). Five rows overstated a tool: `unsafe`, owner in purba, known advisory, and two waiver rows. Each fix is in the commit.

Not verified here: the [B] and [C] rows. Section 6 of the file lists the 18 [C] claims.

Assisted-by: Claude:claude-opus-5-5
