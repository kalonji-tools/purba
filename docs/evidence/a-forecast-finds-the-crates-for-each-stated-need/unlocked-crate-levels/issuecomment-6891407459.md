**Resolution:** [`research/crate-forecast-measure.md` at `24e9e06`](https://github.com/kalonji-tools/purba/blob/24e9e063f54b465c7dbfcbfce2cff5f914c547d1/research/crate-forecast-measure.md). The script that measured is beside it, in [`research/crate-forecast-measure/`](https://github.com/kalonji-tools/purba/tree/24e9e063f54b465c7dbfcbfce2cff5f914c547d1/research/crate-forecast-measure).

Yes, a script can measure blast area and the seven risks of a crate that purba does not lock, with few exceptions. It reads crates.io, builds the crate in a probe crate with two forced lints (`unsafe_code`, `clippy::undocumented_unsafe_blocks`), and reads GitHub. On the 41 crates of [Which needs of the parts not designed yet could a crate meet, and which crates meet purba's criteria for each need?](https://github.com/kalonji-tools/purba/issues/961), with the cut at that file's commit time, its level equals the hand-measured level in 323 of 328 cells. 3 differ and 2 get no level [A].

| input | agree | differ | no level |
|---|:-:|:-:|:-:|
| blast area, upkeep, maintainers, `unsafe`, API churn, owner in purba | 41 each | 0 | 0 |
| upstream review | 39 | 1 (`tokio`) | 1 (`chumsky`) |
| tests | 38 | 2 (`postcard`, `seccompiler`) | 1 (`chumsky`) |

No difference comes from a wrong count. `tokio`'s review moves from 1 to 2 because five of its pull requests return HTTP 404 today, so no script can count their reviews again. `postcard`'s tests move from 1 to 2 because its workflow runs the tests through `ci.sh`, which the script does not read. `seccompiler`'s CI runs on Buildkite, not on GitHub Actions. `chumsky` is on Codeberg, and the script reads GitHub only. Time also moves a level: 21 hours later, `nix` 0.32.0 moves its API churn from 2 to 3. While measuring, I found a trap: cargo does not print the warnings of a registry crate that an earlier probe built in a shared target dir. The script now cleans the crate before each check.

Cost: about 8.5 s for each crate, 2 crates.io requests at 1 per second, about 3 GitHub requests with a token (GraphQL refuses a request without one), and no model tokens. The build runs each crate's build scripts and proc macros, so it runs only in a scratch directory.

No script can give relief, trust, blast area's "another part names the crate's types" (no part has a design), owner in purba's level 2 (whether a record says *when* a person raises the crate), or a level as it was on a past day.

Assisted-by: Claude:claude-opus-5-5
