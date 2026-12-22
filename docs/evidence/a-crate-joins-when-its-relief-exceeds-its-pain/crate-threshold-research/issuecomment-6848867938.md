## Resolved

[`research/crate-criteria.md`](https://github.com/kalonji-tools/purba/blob/24e819f5f79fe483ce88d9d29d25632743ff80c2/research/crate-criteria.md) holds the answer, from 29 sources and 17 issues of the tools' own trackers.

**No source sets one threshold.** Chromium, Fuchsia, Firefox, Wasmtime and rustc each let a crate in only after a person reviews it. The numbers they write down limit cost: size, freshness and licences. They leave quality to the reviewer. OpenSSF and the tools give numbers for activity, and their windows disagree: 90 days, 12 months, 1 year with 270 days of no reply, 365 days, 2 years.

**The evidence is thin.** Only `unsafe` code and known advisories have studies in Rust that tie them to harm. The one study that tested practice scores against vulnerabilities covers npm and PyPI. The scores explain 9 % to 12 % of the variance, and a higher aggregate score came with more reported vulnerabilities. For maintainer count, licence clarity, tests and a `0.x` version, the sources give argument only.

**Every tool says that a person judges its output.** No tool checks a name that imitates another crate, and four of the five malware notices of crates.io describe such a name.

### Red-team

17 quotes were fetched again from the pinned sources, and all 17 match: the RustSec window and its "direct word of a crate author", Scorecard's 90 days and "not necessarily always a problem", cargo-unmaintained's 365, cargo-deny's `unmaintained` and `sources` defaults, the OpenSSF guide's 12 months, Chromium's 16kb and 2 years, Fuchsia's "should not disqualify" and "No default outcome", the 9 % to 12 % and "increased rather than reduced", and Xu's "keep its promise".

Not verified here: the [B] rows (the numbers of ossf/scorecard#5315, the article the OpenSSF guide links, the incidents of S2C2F) and the eleven [C] rows in section 6 of the file.

Assisted-by: Claude:claude-opus-5-5
