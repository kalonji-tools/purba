## Resolved

[The findings](https://github.com/kalonji-tools/purba/issues/1731#issuecomment-7972398286) are posted to this issue. No branch was made.

Most tools count edits, and the compilers let the cutoff grow with the word, to about a third of its letters.
git, cargo and jest allow a fixed number of edits. argparse (`difflib`) and clap (Jaro) use a ratio.
On a tie, most tools take the first name of their list, and rustc, cargo and CPython's `AttributeError` sort that list first.
Only `difflib` gives the name that sorts last. clap gives the last name given, clang names nothing, and git lists each tied name.
For purba's two checks that refuse, the cutoff decides alone.
Seven of the ten candidates would refuse `def toast_bread()`. Only rustc's, TypeScript's and clang's leave it, and of those three only rustc's still catches `tset`.
The findings choose nothing. [Which rule finds the name nearest to a word that purba does not know, when two names are as near?](https://github.com/kalonji-tools/purba/issues/1685) weighs them, and a blind rating scores the forms that it keeps.

The session that filed this issue checked the findings again on 2026-12-23, with its own fetch of each file at its tag:

- Each of the 12 pinned tags exists upstream (`git ls-remote`).
- rustc: `cmp::max(lookup_len, 3) / 3` ([edit_distance.rs L224](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L224)), and `// Make sure error reporting is deterministic.` before a sort by name ([diagnostics.rs L3112-L3113](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_resolve/src/late/diagnostics.rs#L3112-L3113)).
- CPython: `MOVE_COST 2`, `CASE_COST 1` ([suggestions.c L11-L12](https://github.com/python/cpython/blob/v3.15.3/Python/suggestions.c#L11-L12)), and `(name_size + item_size + 3) * MOVE_COST / 6` ([L162](https://github.com/python/cpython/blob/v3.15.3/Python/suggestions.c#L162)).
- clang: `TypoLen / ED < 3` ([SemaLookup.cpp L5498](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp#L5498)), and `// If only a single name remains, return that result.` ([L5515](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp#L5515)).
- TypeScript: `0.34`, `0.4` plus 1, and `0.1` for a change of case ([core.ts L2170-L2171](https://github.com/microsoft/TypeScript/blob/v6.0.3/src/compiler/core.ts#L2170-L2171), [L2221](https://github.com/microsoft/TypeScript/blob/v6.0.3/src/compiler/core.ts#L2221)).
- git: `SIMILARITY_FLOOR 7` under "An empirically derived magic number" ([help.c L636-L637](https://github.com/git/git/blob/v2.98.0/help.c#L636-L637)), and the weights `levenshtein(cmd, candidate, 0, 2, 1, 3) + 1` ([L702](https://github.com/git/git/blob/v2.98.0/help.c#L702)).
- clap: `strsim::jaro` and `confidence > 0.7` ([suggestions.rs L19-L21](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/features/suggestions.rs#L19-L21)).
- cargo: both words in lower case ([edit_distance.rs L14-L15](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs#L14-L15)), and a limit of 3 ([L105](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs#L105)).
- `difflib`: `_nlargest(n, result)` ([difflib.py L713](https://github.com/python/cpython/blob/v3.15.3/Lib/difflib.py#L713)). argparse: `get_close_matches(value, action.choices, 1)` ([argparse.py L2831](https://github.com/python/cpython/blob/v3.15.3/Lib/argparse.py#L2831)).
- jest: `allowedOptions.find(…)` with `steps < 3`, so the first name within the cutoff wins ([utils.ts L56-L58](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-validate/src/utils.ts#L56-L58)).
- The arithmetic of `toast` and `tset` against `test`, for rustc, CPython, TypeScript, clang and git.

One note on a link: the git row cites help.c L616-L623 with its other ranges. Those lines sort the tied names. The weights sit at L702, inside the cited L674-L772.

Assisted-by: Claude:claude-opus-5-5

