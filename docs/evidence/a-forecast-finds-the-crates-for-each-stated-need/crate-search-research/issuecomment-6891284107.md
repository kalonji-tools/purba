Findings: [`research/crate-forecast-sources.md` at `732f6fb`](https://github.com/kalonji-tools/purba/blob/732f6fb60a4443ae60a6dcd3e8d23fb160500553/research/crate-forecast-sources.md), on the branch `research/crate-forecast-sources`, which never merges.

**Sources.** Twelve sources can list crates. Only the crates.io API returns crates for a need's words directly, with no key and no ban on scripts. Its limit is one request per second. The crates.io dump (daily, 2.2 GB, no rate limit), blessed.rs, awesome-rust and the Rust Cookbook are files, so a script brings its own matcher. GitHub search returns repositories, not crates. lib.rs disallows `/search` and `/keywords/` in its `robots.txt`. libraries.io answers `401` with no API key. deps.dev and ecosyste.ms take a package name, not free words. No tool found takes a need's sentence and returns crates for it.

**Recall against the 41 crates of [Which needs of the parts not designed yet could a crate meet, and which crates meet purba's criteria for each need?](https://github.com/kalonji-tools/purba/issues/961)**, with the need's own words, in each mode's top 50:

| mode | crates of 41 |
|---|---|
| crates.io, one content word at a time as `keyword=` | 20 |
| dump, word-count score inside the eight projects' lock files | 20 |
| crates.io, one content word at a time as `q=` | 19 |
| dump, any word as a keyword | 19 |
| awesome-rust · dump word-count score · blessed.rs | 7 · 7 · 4 |
| crates.io, the need's whole sentence as `q=` · GitHub search | 0 · 0 |
| **all modes together** | **26** |

The manifests of eight comparable projects hold 32 of the 41 in their `Cargo.lock` files, but among 1,282 crates, and they do not say which need a crate meets.

**The gap is one of words.** Fifteen crates are in no mode's top 50. In 15 of their 19 (need, candidate) pairs, the crate's name, keywords and description share no content word with the need. A need says "fork a process for each assay"; `rustix` says "syscalls". The whole sentence fails because crates.io ANDs every word and indexes READMEs, so long READMEs win.

**Repeatability.** A source pinned to a snapshot repeats byte for byte: a dump date, a list commit, a lock SHA. Two crates.io runs, about 7.5 minutes apart, gave the same 50 crates in the same order for all 262 queries. Only match counts grew, by 1 to 7. Ties break by 90-day downloads, so movement over days is possible. It was not measured [C].

**[C] gaps:** recall of lib.rs (robots) and libraries.io (key); deps.dev's rate limit; how often crates.io refreshes its 90-day counts; whether a person's rewording of each need closes the gap; whether a tool driven by a language model proposes crates from a sentence.

Assisted-by: Claude:claude-opus-5-5
