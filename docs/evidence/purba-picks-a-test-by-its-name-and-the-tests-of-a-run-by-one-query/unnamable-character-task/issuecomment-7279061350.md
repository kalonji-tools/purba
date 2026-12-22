## Spec correction 2

This corrects [the spec](https://github.com/kalonji-tools/purba/issues/1323#issuecomment-7278134901) and [the spec correction](https://github.com/kalonji-tools/purba/issues/1323#issuecomment-7278707670). The claims reader of the post pass found one sentence that the source does not hold, and facts with no output that decides them.

- **"`is_word` … is as the issue quotes it" was wrong.** The issue quotes no code. It links [L192-L195 at `a76e5924`](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/query/src/lib.rs#L192-L195). At `8c8f152c`, `is_word` is a `#[must_use] pub fn` at [L192-L196](https://github.com/kalonji-tools/purba/blob/8c8f152c/crates/query/src/lib.rs#L192-L196), and takes the same characters.
- **What a run gives, the typed queries, the results under "Disclosed", and the results of the tests came from a prototype with no commit.** [Probes 2](https://github.com/kalonji-tools/purba/pull/1328#issuecomment-7279029085) measure them again on a wheel of `ffb0d0bb`, the head of the pull request, with its script and its output. Each result of the spec holds there.
- **The facts of "The crate" showed no output.** These are the commands and what they printed on 2026-11-30. `curl` read crates.io, and `github.sh` read GitHub. The source of `unicode-ident` 1.0.24 is the one that `Cargo.lock` locks.

  ```text
  $ curl -s https://crates.io/api/v1/crates/unicode-ident/owners >owners.json
  $ curl -s https://crates.io/api/v1/crates/unicode-ident/versions >versions.json
  $ jq -r '.users[] | "\(.login) \(.kind)"' owners.json
  dtolnay user
  
  $ jq -r '.versions[] | select(.yanked|not) | "\(.num) \(.created_at[0:10])"' versions.json | head -3
  1.0.27 2026-10-12
  1.0.26 2026-09-17
  1.0.25 2026-09-16
  
  $ jq -r '[.versions[].num | split(".")[0]] | unique | join(" ")' versions.json
  0 1
  
  $ jq -r --arg until 2026-11-30T23:59:59Z --arg v 1.0.24 -f scripts/forecast/versions.jq versions.json   # upkeep churn
  1 1
  
  $ scripts/forecast/github.sh OUT dtolnay/unicode-ident 2026-11-30T23:59:59Z; cat review.txt tests.txt
  2 30 2026-02-16 2026-10-30
  observed https://github.com/dtolnay/unicode-ident/actions/runs/46336614763
  
  $ grep -n -e unsafe -e SAFETY unicode-ident-1.0.24/src/*.rs
  src/lib.rs:267:    unsafe { LEAF.0.get_unchecked(offset) }.wrapping_shr(ch as u32 % 8) & 1 != 0
  src/lib.rs:280:    unsafe { LEAF.0.get_unchecked(offset) }.wrapping_shr(ch as u32 % 8) & 1 != 0
  
  $ wc -l unicode-ident-1.0.24/src/*.rs
    281 src/lib.rs
    653 src/tables.rs
    934 total
  
  $ grep -n UNICODE_VERSION unicode-ident-1.0.24/src/tables.rs
  12:pub const UNICODE_VERSION: (u8, u8, u8) = (17, 0, 0);
  ```

  The only major release above 0 is 1, so API churn is 1. No `SAFETY` comment stands in the source, so `unsafe` is 3.
- **"Six places call it", the count of crates, "XID_Continue holds XID_Start", and "no record says when a person raises the crate" showed no output.** In a clone at `ffb0d0bb`:

  ```text
  $ git grep -n -w is_word 8c8f152c -- crates/query/src crates/selection/src
  8c8f152c:crates/query/src/lib.rs:194:pub fn is_word(c: char) -> bool {
  8c8f152c:crates/query/src/lib.rs:200:    is_word(c) || matches!(c, '*' | '?')
  8c8f152c:crates/query/src/lib.rs:205:    let end = text.find(|c| !is_word(c)).unwrap_or(text.len());
  8c8f152c:crates/query/src/lib.rs:253:        literal_term("name(", is_word, "a name", Query::Name),
  8c8f152c:crates/query/src/lib.rs:257:            cut_err(take_while(1.., is_word).context(expected("a path"))),
  8c8f152c:crates/query/src/lib.rs:302:    let word = take_while(1.., is_word).parse_next(input)?;
  8c8f152c:crates/selection/src/stage_one.rs:193:            let quoted = if !purba_query::is_word(c) {
  
  $ git grep -n -e unicode-ident -e unicode_ident 8c8f152c -- docs .github
  exit 1
  
  $ cargo tree -p purba-query -e normal,dev --prefix none   # at ffb0d0bb
  purba-query v0.0.0
  unicode-ident v1.0.24
  winnow v1.0.5
  
  $ cargo tree -p purba-selection -e normal,dev --prefix none | sort -u | grep -vc "^purba"
  82
  
  $ cargo tree -i winnow -e normal --depth 1
  winnow v1.0.5
  ├── purba-query v0.0.0
  ├── toml v1.2.3+spec-1.1.0
  └── toml_parser v1.1.7+spec-1.1.0
  
  $ cargo tree -i unicode-ident -e normal --depth 1
  unicode-ident v1.0.24
  ├── proc-macro2 v1.0.107
  ├── purba-query v0.0.0
  ├── ruff_python_parser v0.0.23
  ├── ruff_python_trivia v0.0.23
  ├── syn v2.0.119
  └── syn v3.0.9

  $ cargo run   # a crate of its own, with unicode-ident = "=1.0.24", that counts each char
  XID_Start 145893; XID_Start and not XID_Continue 0
  ```

  The first line is the definition, and six lines call it. No record and no workflow names `unicode-ident` at `8c8f152c`.
- **In the spec correction, the link of `path(…)`, `@` and a call named 104 lines.** It now links [L199-L201](https://github.com/kalonji-tools/purba/blob/b110d3a5/crates/query/src/lib.rs#L199-L201), [L257](https://github.com/kalonji-tools/purba/blob/b110d3a5/crates/query/src/lib.rs#L257) and [L302](https://github.com/kalonji-tools/purba/blob/b110d3a5/crates/query/src/lib.rs#L302). Its "column 13" is in [the job `rust ubuntu-latest` of `2b52e7ae`](https://github.com/kalonji-tools/purba/actions/runs/46420403981/job/141853872770). Its limit of 100 is [`.editorconfig` L8](https://github.com/kalonji-tools/purba/blob/b110d3a5/.editorconfig#L8), and `ec` printed `128: Line too long (113 instead of 100)` for the refused commit.
- **"`mise run lint` exits 0 on the change" named no commit.** In a clean worktree at `ffb0d0bb`, `GITHUB_TOKEN=… mise run lint` exits 0. It ran `lint:cargo-scripts`, `lint:crates`, `lint:gates`, `lint:index`, `lint:licences`, `lint:links`, `lint:macos-jobs`, `lint:manifests`, `lint:needs`, `lint:order`, `lint:pins`, `lint:placement`, `lint:readers`, `lint:records`, `lint:rust`, `lint:shell`, `lint:style` and `lint:wiring`.

Assisted-by: Claude:claude-opus-5-5
