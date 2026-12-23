## Findings: how other tools find the nearest name to an unknown word

Most tools count edits. The compilers allow about a third of the word, so their cutoff grows with its length.
git, cargo and jest use a fixed number of edits. argparse (`difflib`) and clap (Jaro) use a ratio instead.
On a tie, most tools take the first name of their list. rustc, cargo and CPython's `AttributeError` sort that list first.
So those three give the name that sorts first. Only `difflib` gives the name that sorts last.
clap gives the last name it was given. clang names nothing on a tie. git lists every tied name.
Tools with a fixed cutoff accept far names for short words: git and cargo both answer `a.b` with `add`.
Projects changed a metric, a cutoff or a tie rule after complaints: rustc four times, CPython, clap, cargo and git.
For the two checks that refuse, the cutoff decides alone: of the ten finders below, seven would refuse `def toast_bread()`.

How to read the tiers: **[A]** = fetched or run this session, with the command in Sources. **[B]** = relayed and not checked again. **[C]** = could not establish.
In the pictures, *probe* means the real tool ran on this machine. *port* means my copy of the pinned source ran; the copy is at `/tmp/claude-1685-research/probe/probe.py`.

### Pictures, one per tool

```
rustc ── edits (a swap is 1) ≤ ⌊max(len,3)/3⌋ ── tie: first of a list sorted by name
  typed   offered          gives            how
  user3   user1 user2      user1            probe rustc 1.99.0
  user3   user2 user1      user1            probe; declared in the other order
  tset    test             test             1 edit, cutoff 1
  toast   test             (nothing)        2 edits, cutoff 1
```

```
CPython NameError / AttributeError ── weighted edits ≤ (len+len+3)·2/6 ── tie: first of its list
  typed   offered          gives            how
  user3   user1 user2      user1            probe 3.13.13 and 3.14.7, NameError
  user3   user2 user1      user2            NameError: the first defined wins
  user3   user2 user1      user1            AttributeError: the list is sorted first
  toast   test             test             cost 4, cutoff 4
  tset    test             (nothing)        a swap is two changes: cost 4, cutoff 3
  a.b     slow network     (nothing)
```

```
clang ── edits ≤ ⌊len/3⌋ ── tie: names nothing
  typed   offered          gives                         how
  user3   user1            did you mean 'user1'?         probe clang 21.1.8
  user3   user1 user2      (nothing)                     probe: a tie
  tset    test             (nothing)                     2 edits, cutoff 1
  toast   test             (nothing)
```

```
TypeScript ── add/drop 1, change 2, case-only 0.1; < ⌊0.4·len⌋+1 ── tie: first given
  typed   offered          gives            how
  user3   user1 user2      user1            port of v6.0.3
  tset    test             (nothing)        a swap costs 2, cutoff 1.9
  toast   test             (nothing)        cost 3, cutoff 2.9
```

```
git ── swap 0, change 2, add 1, drop 3; score < 7 ── tie: lists every tied name
  typed   offered               gives                    how
  user3   aliases user1 user2   user1, user2 (both)      probe git 2.54.0
  a.b     aliases slow network  add                      probe: a built-in command
  tset    alias test            test                     a swap costs 0
  toast   alias test            test                     score 6
```

```
clap ── Jaro > 0.7 ── tie: the last given (value, flag); a subcommand lists all
  typed   offered          gives            how
  user3   user1 user2      user2            port of v4.6.10; Jaro 0.867 each
  user3   user2 user1      user1
  te      test temp        temp             clap's own test flag_ambiguous
  toast   test             test             Jaro 0.783
  tset    test             test             Jaro 0.917
```

```
cargo ── edits (a swap is 1) in lower case ≤ 3 ── tie: first of a sorted map
  typed   offered               gives        how
  user3   aliases user1 user2   user1        probe cargo 1.99.0
  a.b     aliases slow network  add          probe: a built-in command
  toast   (its commands)        test         probe
  tset    (its commands)        test         probe
```

```
argparse (difflib) ── ratio 2·M/T ≥ 0.6 ── tie: the name that sorts last
  typed   choices          gives                       how
  user3   user1 user2      maybe you meant 'user2'?    probe 3.14.7
  user3   user2 user1      maybe you meant 'user2'?    the same in both orders
  a.b     slow network     (nothing)
  toast   test             maybe you meant 'test'?     ratio 0.667
  tset    test             maybe you meant 'test'?     ratio 0.75
```

```
pytest (unknown fixture) ── no metric ── no tie
  typed   offered          gives
  user3   user1 user2      fixture 'user3' not found
                           available fixtures: <every fixture, sorted>
```

```
jest (unknown option) ── Levenshtein < 3 ── the first name within the cutoff
  typed   offered          gives            how
  user3   user1 user2      user1            port of v30.5.2
  user3   user2 user1      user2            not the nearest: the first that passes
```

### Comparison

| tool, version read | metric | cutoff | grows with length | tie | case | shown | source · tier |
|---|---|---|---|---|---|---|---|
| rustc 1.100.1 | edits: change, add, drop, swap neighbours (restricted Damerau-Levenshtein) | ≤ ⌊max(len, 3) / 3⌋ of the typed word | yes | first of the list; the path resolver sorts the list by name, so it sorts first | a match that ignores case wins first; else case counts | 1 | [edit_distance.rs L203-L271](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L203-L271), [late/diagnostics.rs L3111-L3119](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_resolve/src/late/diagnostics.rs#L3111-L3119) · [A] |
| CPython 3.15.3, `NameError` and `AttributeError` | edits: change, add, drop each cost 2; a change of case only costs 1; no swap | cost ≤ (len word + len name + 3) × 2 / 6 | yes, of both words | first of the list: `NameError` = locals, globals, builtins as defined; `AttributeError` = sorted | half cost | 1 | [suggestions.c L127-L178](https://github.com/python/cpython/blob/v3.15.3/Python/suggestions.c#L127-L178), [traceback.py L1869-L1879](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1869-L1879), [L1928-L1941](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1928-L1941) · [A] |
| CPython 3.15.3, keyword in a `SyntaxError` | the finder above, then `difflib` at ratio ≥ 0.5, up to 3 names | as above, and 0.5 | yes | the first name that makes the line compile | as above | 1 | [traceback.py L1486-L1518](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1486-L1518) · [A] |
| clang 23.1.8 | edits: change, add, drop (Levenshtein) | ≤ ⌊len / 3⌋ of the typed word; a word under 3 letters gets none | yes | **names nothing** | counts | 1 or 0 | [SemaLookup.cpp L4724-L4756](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp#L4724-L4756), [L5494-L5552](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp#L5494-L5552) · [A] |
| TypeScript 6.0.3 | edits: add or drop 1, change 2, a change of case only 0.1 | < ⌊0.4 × len⌋ + 1, and lengths differ by ≤ max(2, ⌊0.34 × len⌋); a name under 3 letters only by case | yes | first given | 0.1 | 1 | [core.ts L2155-L2244](https://github.com/microsoft/TypeScript/blob/v6.0.3/src/compiler/core.ts#L2155-L2244) · [A] |
| GCC | Damerau-Levenshtein; a change of case is half a move | `(longer + 2) // 3 if longer - shorter >= 2 else max(longer // 3, 1)` | yes | not relayed | half | not relayed | relayed in [cpython#82711](https://github.com/python/cpython/issues/82711#issuecomment-1093844801) (2021) · [B] |
| git 2.98.0 | weighted edits: swap 0, change 2, add 1, drop 3; a common command that starts with the word scores 0 | score < 7, so a cost ≤ 5 | no | **lists every tied name**, sorted by name; it runs a command only when one name is best | counts | all tied | [help.c L616-L623](https://github.com/git/git/blob/v2.98.0/help.c#L616-L623), [L636-L638](https://github.com/git/git/blob/v2.98.0/help.c#L636-L638), [L674-L772](https://github.com/git/git/blob/v2.98.0/help.c#L674-L772), [levenshtein.c L32-L72](https://github.com/git/git/blob/v2.98.0/levenshtein.c#L32-L72) · [A] |
| clap 4.6.10 | Jaro similarity (strsim 0.11.1) | > 0.7 | a ratio, so it scales | the **last given** for a value or a flag; a subcommand lists all, nearest last | counts | 1, or all for a subcommand | [suggestions.rs L4-L37](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/features/suggestions.rs#L4-L37), [L62](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/features/suggestions.rs#L62), [L147-L152](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/features/suggestions.rs#L147-L152), [parser.rs L547-L560](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/parser.rs#L547-L560), [error/mod.rs L460](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/error/mod.rs#L460), [strsim lib.rs L90-L164](https://github.com/rapidfuzz/strsim-rs/blob/v0.11.1/src/lib.rs#L90-L164) · [A] |
| cargo `3acc79c0` (in Rust 1.100.1) | edits with swap, both words in lower case | ≤ 3 | no | first of the list; commands come from a sorted map, so it sorts first | ignored | 1 | [edit_distance.rs L8-L15](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs#L8-L15), [L96-L108](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs#L96-L108), [main.rs L165](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/bin/cargo/main.rs#L165), [L278-L283](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/bin/cargo/main.rs#L278-L283) · [A] |
| argparse 3.15.3 | `difflib` ratio 2·M/T | ≥ 0.6 | a ratio, so it scales | **sorts last** | counts | 1 | [argparse.py L2828-L2835](https://github.com/python/cpython/blob/v3.15.3/Lib/argparse.py#L2828-L2835), [difflib.py L667-L715](https://github.com/python/cpython/blob/v3.15.3/Lib/difflib.py#L667-L715) · [A] |
| pytest 9.2.0 | none | none | — | — | — | every fixture, sorted | [fixtures.py L1007-L1021](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L1007-L1021) · [A] |
| jest 30.5.2 | Levenshtein (`leven`) | < 3 | no | the first name within the cutoff, even when a later name is nearer | counts | 1 | [utils.ts L52-L62](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-validate/src/utils.ts#L52-L62), [leven index.js L5-L73](https://github.com/sindresorhus/leven/blob/v3.1.0/index.js#L5-L73) · [A] |

Notes on the table, each [A]:

- argparse suggests only for a bad choice or subcommand name. An unknown option still reads `unrecognized arguments`. The suggestion is on by default from 3.15; 3.14.11 has `suggest_on_error=False` ([argparse.py L1884 at v3.14.11](https://github.com/python/cpython/blob/v3.14.11/Lib/argparse.py#L1884)).
- `difflib.get_close_matches` keeps `(ratio, name)` pairs and takes `heapq.nlargest` of them. So on equal ratios the larger name, the one that sorts last, wins ([difflib.py L33](https://github.com/python/cpython/blob/v3.15.3/Lib/difflib.py#L33), [L708-L715](https://github.com/python/cpython/blob/v3.15.3/Lib/difflib.py#L708-L715)).
- rustc's resolver sorts with the comment `// Make sure error reporting is deterministic.` ([L3112](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_resolve/src/late/diagnostics.rs#L3112)).
- git's cutoff carries the comment `/* An empirically derived magic number */` ([help.c L636](https://github.com/git/git/blob/v2.98.0/help.c#L636)).
- clang's tie rule reads `// If only a single name remains, return that result.` When the second name has the same distance, clang fails the correction ([L5515-L5552](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp#L5515-L5552)).

### Complaints that changed a metric, a cutoff or a tie rule

```
 project  what users saw                       what changed                 kind
 rustc    prinltn!  → print                    swap counts as one edit      metric
 rustc    读文      → Ok                        count letters, not bytes     cutoff
 rustc    forced_capture → capture             re-rank a tie by plain edits tie rule
 rustc    Foo::BAR  → no hint for Bar          a match that ignores case    case
 CPython  v → id,  vvv → abs                   cutoff ≈ difflib ratio ≥ 2/3 cutoff
 clap     alignmentScorr → alignmentStart      Jaro-Winkler → Jaro          metric
 cargo    C → b  (every letter 1 edit away)    compare in lower case        case (a tie)
 git      ..daab02 → ran read-tree             autocorrect obeys the floor  cutoff
 git      st → no status                       a prefix of a common cmd = 0 metric
```

1. **rustc, `prinltn!`: the metric.** A user asked on internals.rust-lang.org on 2023-01-29 ([t/18227](https://internals.rust-lang.org/t/18227)) [A]:
   > Does anyone know what the algorithm used was that determined that “print” is more similar to “prinltn” than “println” is?

   [PR #108200](https://github.com/rust-lang/rust/pull/108200) (merged 2023-02-20) moved to restricted Damerau-Levenshtein [A]. It says: "This was first brought up on IRLO when it was noticed that the diagnostic for `prinltn!` (transposed L and T) was `print!` and not `println!`."
   Under plain Levenshtein both names are 2 edits away. So this was a tie, and the tie went to `print` (port, self-check in the script) [A].

2. **rustc, `读文`: the cutoff.** [Issue #72553](https://github.com/rust-lang/rust/issues/72553) (2020-05-24) [A]:
   > To me `读文` and `Ok` don't seem like they would be similar enough to meet the threshold for showing such a suggestion. Can we calibrate this better for short idents?

   [PR #118381](https://github.com/rust-lang/rust/pull/118381) (merged 2023-11-28) closed it. Its words: "Otherwise the suggestions can be off-base for non-ASCII identifiers." The cutoff now counts letters, not bytes ([edit_distance.rs L220-L224](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L220-L224)) [A].

3. **rustc, `forced_capture`: the tie rule.** [Issue #109291](https://github.com/rust-lang/rust/issues/109291) (2023-03-18) [A]:
   > It would be better to suggest `force_capture` rather than `capture`, as that was the function I was looking for.

   [PR #109395](https://github.com/rust-lang/rust/pull/109395) (merged 2023-04-06) fixed it. Names that tie under the substring score are now ranked again by plain edits ([L254-L265](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L254-L265)) [A].

4. **rustc, `BAR` and `Bar`: case.** [Issue #86170](https://github.com/rust-lang/rust/issues/86170) (2021-06-09) [A]:
   > Ideally the output should include a note suggesting the variant with the same name (but different case):

   [PR #89956](https://github.com/rust-lang/rust/pull/89956) (merged 2021-10-19): a name equal when case is ignored now wins before any edit count ([L212-L218](https://github.com/rust-lang/rust/blob/1.100.1/compiler/rustc_span/src/edit_distance.rs#L212-L218)) [A].

5. **CPython, `v` → `id`: the cutoff, twice.** On the tracking issue, a contributor posted this output on 2021-04-25 ([cpython#82711](https://github.com/python/cpython/issues/82711#issuecomment-1093844798)) [A]:
   ```
   NameError: name 'v' is not defined. Did you mean: 'id'?
   NameError: name 'vv' is not defined. Did you mean: 'id'?
   NameError: name 'vvv' is not defined. Did you mean: 'abs'?
   ```

   The first fix, [`284c52d`](https://github.com/python/cpython/commit/284c52da092438522949d6f96d8c1f9ff37f9f00), was "Require 50% similarity in NameError and AttributeError suggestions" [A].
   The second, [`80a2a4e`](https://github.com/python/cpython/commit/80a2a4ed7d090fff2584302f07315d567109bca9), set today's cutoff and said [A]:
   ```
   - Make case-swaps half the cost of any other edit
   …
   - Set threshold to `(name_size + item_size + 3) * MOVE_COST / 6`.
     - Reasoning: similar to `difflib.SequenceMatcher.ratio()` >= 2/3:
   ```

   Before both, the cutoff was a fixed `MAX_DISTANCE 3` (the diff of `80a2a4e`) [A].

6. **clap, `alignmentScorr`: the metric.** [Issue #4660](https://github.com/clap-rs/clap/issues/4660) (2023-01-23) [A]:
   > `alignmentScore` is much much closer by any string metric to `alignmentScorr` than `alignmentStart` -> clear bug

   [PR #4668](https://github.com/clap-rs/clap/pull/4668) (merged the same day) changed `jaro_winkler > 0.8` to `jaro > 0.7`. Its diff added `// Confidence of 0.7 so that bar -> baz is suggested` [A].
   The source still says why ([suggestions.rs L17-L18](https://github.com/clap-rs/clap/blob/v4.6.10/clap_builder/src/parser/features/suggestions.rs#L17-L18)) [A]:
   > GH #4660: using `jaro` because `jaro_winkler` implementation in `strsim-rs` is wrong causing strings with common prefix >=10 to be considered perfectly similar

7. **cargo, a capital letter: case, through a tie.** [PR #10224](https://github.com/rust-lang/cargo/pull/10224) (merged 2021-12-24) [A]:
   > When typing in a single character shortcut as a capital, it always returns `b` as the suggestion as every one-letter abbreviation is a lev distance 1 away from the capitalized one.

   Every one-letter command tied at 1 edit, and the tie gave `b`. The fix compares in lower case ([edit_distance.rs L9-L15](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs#L9-L15)) [A].

8. **git, `..daab02`: the cutoff, for an action.** Commit [`06500a0`](https://github.com/git/git/commit/06500a029953164a3110c705ae579ef43548d006) (2009-12-15) [A]:
   > But if help.autocorrect was non-zero (i.e., a delay after which the command is run automatically), the latter restriction on dissimilarity was not obeyed.
   >
   > In my case, this happened:
   ```
    $ git ..daab02
    WARNING: You called a Git command named '..daab02', which does not exist.
    Continuing under the assumption that you meant 'read-tree'
    in 4.0 seconds automatically...
   ```

   The fix "reuses the similarity limit that is also applied when the list of suggested commands is printed" [A].

9. **git, `git st`: the metric.** Commit [`6612b9e`](https://github.com/git/git/commit/6612b9e471a3e25079dac5257ead8cf6abe68575) (2010-11-26) [A]:
   > If someone runs "git st", the command "git status" is not suggested because it's not one of the closest levenshtein-neighbour.

   Since then a common command that starts with the typed word scores 0 ([help.c L687-L699](https://github.com/git/git/blob/v2.98.0/help.c#L687-L699)) [A].

### One finder that suggests and also acts or refuses

purba's two fixed-word checks refuse; the other twelve sites suggest. Three surveyed tools mix the two jobs.

- **git** uses one score and one floor to list names and to run a command. It runs one only when one name is best: `n == 1 && SIMILAR_ENOUGH(best_similarity)` ([help.c L726-L727](https://github.com/git/git/blob/v2.98.0/help.c#L726-L727)) [A]. Case 8 above is the false action that a missing floor caused [A].
- **CPython** uses its `NameError` finder for a misspelt keyword in a `SyntaxError` too. It adds `difflib` at a looser ratio of 0.5. It names a keyword only when the swapped line compiles ([traceback.py L1505-L1509](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1505-L1509)) [A]. The source says why: "If the original code doesn't raise SyntaxError, we can't validate that a keyword replacement actually fixes anything" ([L1455-L1462](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1455-L1462)) [A].
- **pytest** refuses a likely typo of one fixed word by a list, not a metric. `parameterize`, `parametrise` and `parameterise` fail with `Unknown '{name}' mark, did you mean 'parametrize'?` ([structures.py L638-L641](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L638-L641)) [A].
- A looser cutoff gave false suggestions in cases 2, 5 and 8 above. Case 8 is the only one where the result was an action, not a hint [A].
- [C] In the code read, no surveyed tool refuses a name by its edit count to a fixed word, as purba's [name-near] does.

### Candidates for purba

Each candidate is one metric, one cutoff and one rule on a tie. The first three are purba's own. The rest copy one surveyed tool each. None is chosen.

Each box shows the same five things:

- `use(db, user3=…)`, where db takes user1, user2, in the tester's order. The line keeps purba's words ([fixtures lib.rs L576-L585](https://github.com/kalonji-tools/purba/blob/f1fcc80f/crates/fixtures/src/lib.rs#L576-L585)).
- The same with the tester's order user2, user1.
- The tag `a.b` when the tags are slow, network ([tag.rs L83-L85](https://github.com/kalonji-tools/purba/blob/f1fcc80f/crates/selection/src/tag.rs#L83-L85)).
- `near("toast", ["test"])` and `near("tset", ["test"])`.
- Whether [name-near] would refuse `def toast_bread()`. Its first word is `toast`. Today purba does not refuse it: `toast` is 2 edits from `test` ([near.rs L84-L86](https://github.com/kalonji-tools/purba/blob/f1fcc80f/crates/selection/src/near.rs#L84-L86)).

Every result below is from the port script, and the probes agree where a real tool ran [A].

```
ratio ≥ 0.6, first given                                 purba `close` today
  metric  difflib ratio 2·M/T     cutoff ≥ 0.6     tie  first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → test (0.667)      tset → test (0.75)
  refuses def toast_bread()?  yes
```

```
ratio ≥ 0.6, sorts last                                  purba `near` today, argparse
  metric  difflib ratio 2·M/T     cutoff ≥ 0.6     tie  the name that sorts last
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user2?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → test (0.667)      tset → test (0.75)
  refuses def toast_bread()?  yes
```

```
edits, no cutoff, first given                            purba `nearest` today
  metric  change, add, drop, swap     cutoff none      tie  first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"; did you mean "slow"?
  near    toast → test              tset → test
  refuses def toast_bread()?  yes, and every other function that is not a test
```

```
edits ≤ a third of the word, first given                 rustc
  metric  change, add, drop, swap     cutoff ≤ ⌊max(len,3)/3⌋ of the word     tie  first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → nothing (2 > 1)   tset → test (1)
  refuses def toast_bread()?  no
```

```
weighted edits ≤ a third of both words, first given      CPython
  metric  change, add, drop cost 2; case only 1; no swap
  cutoff  cost ≤ (len word + len name + 3)·2/6             tie  first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → test (4 ≤ 4)      tset → nothing (4 > 3)
  refuses def toast_bread()?  yes, but not def tset_bread()
```

```
edits ≤ 3 in lower case, first given                     cargo
  metric  change, add, drop, swap; lower case     cutoff ≤ 3     tie  first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"      (slow is 4 edits away)
  near    toast → test (2)          tset → test (1)
  refuses def toast_bread()?  yes
```

```
Jaro > 0.7, last given                                   clap
  metric  Jaro similarity     cutoff > 0.7     tie  last given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user2?
  order   user2, user1  →  did you mean user1?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → test (0.783)      tset → test (0.917)
  refuses def toast_bread()?  yes
```

```
weighted edits ≤ 0.4 of the word, first given            TypeScript
  metric  add, drop 1; change 2; case only 0.1
  cutoff  < ⌊0.4·len⌋+1; lengths within max(2, ⌊0.34·len⌋); under 3 letters by case only
  tie     first given
  use     use(db, …) gives user3, which is no parameter of db …: did you mean user1?
  order   user2, user1  →  did you mean user2?
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → nothing (3)       tset → nothing (2)
  refuses def toast_bread()?  no, and not def tset_bread() either
```

```
edits ≤ a third of the word, nothing on a tie            clang
  metric  change, add, drop     cutoff ≤ ⌊len/3⌋; under 3 letters none     tie  name nothing
  use     use(db, …) gives user3, which is no parameter of db …: db takes user1, user2
  order   user2, user1  →  db takes user2, user1
  tag     [tool.purba.tags] holds no tag "a.b"
  near    toast → nothing (2 > 1)   tset → nothing (2 > 1)
  refuses def toast_bread()?  no, and not def tset_bread() either
```

```
weighted edits, score < 7, every tied name               git
  metric  swap 0, change 2, add 1, drop 3 (word → name)     cutoff score < 7
  tie     every tied name, sorted by name
  use     names user1 and user2 (purba has no words yet for two names)
  order   user2, user1  →  user1 and user2
  tag     [tool.purba.tags] holds no tag "a.b"                  (score 8)
  near    toast → test (score 6)    tset → test (score 1)
  refuses def toast_bread()?  yes
```

What the boxes show, in plain words:

- Only the tie rule decides `user3`, because both names pass every cutoff. "First given" and "last given" follow the tester's order. "Sorts last", "nothing" and "every tied name" give the same answer in both orders.
- `a.b` gets no name under every candidate with a cutoff. Only "no cutoff" names `slow`.
- For the two checks that refuse, the cutoff alone decides, because one name is on offer. With no cutoff, [name-near] would refuse every function that is not a test.
- Three candidates leave `toast` alone: rustc's, TypeScript's and clang's. Of those, only rustc's still catches `tset`, because it counts a swap as one edit.

### Could not establish, and relayed

- [C] TypeScript 7 (tag `v7.1.2`) is a Go port and has no `src/compiler/core.ts`. I did not find or read its rule.
- [C] rustc callers other than the path resolver (fields, methods, lints) may not sort their names first. I read only the path resolver.
- [C] cargo's other sites (features, packages, targets) may pass names in another order. I read only the unknown command.
- [C] pytest: I read only the fixture and the mark messages. Another message or a plugin may suggest a near name.
- [C] jest asks for `leven` `^3.1.0`. I read `v3.1.0`, not the version an install resolves.
- [C] I found no complaint that asked for "sorts first" or "sorts last" as such. The two tie complaints found (rustc `prinltn`, cargo `b`) were fixed by the metric or by case.
- [B] GCC's metric and cutoff come from a 2021 comment on cpython#82711. I did not read GCC's source.
- [B] The probes ran older local builds than the sources read: git 2.54.0 (source 2.98.0), rustc and cargo 1.99.0 (source 1.100.1), clang 21.1.8 (source 23.1.8), Python 3.13.13 and 3.14.7 (source 3.15.3). Each probe agreed with the source. I did not diff the versions line by line.
- [B] CPython first calls the C finder (`_suggestions`, [L1960-L1967](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1960-L1967)). Its Python fallback also caps the cost below the word's length ([L1976](https://github.com/python/cpython/blob/v3.15.3/Lib/traceback.py#L1976)). For the words above, both give the same answer.

### Sources

Each line was fetched on 2026-12-23. Raw files came with `curl -sS -o <file> <url>`; GitHub data came with `gh`.

Source files, pinned:

- `https://raw.githubusercontent.com/rust-lang/rust/1.100.1/compiler/rustc_span/src/edit_distance.rs`
- `https://raw.githubusercontent.com/rust-lang/rust/1.100.1/compiler/rustc_resolve/src/late/diagnostics.rs`
- `gh api repos/rust-lang/rust/contents/src/tools/cargo?ref=1.100.1` → cargo submodule `3acc79c0c841844675bc53a605922dbfc441e750`
- `https://raw.githubusercontent.com/rust-lang/cargo/3acc79c0c841844675bc53a605922dbfc441e750/src/util/edit_distance.rs`
- `https://raw.githubusercontent.com/rust-lang/cargo/3acc79c0c841844675bc53a605922dbfc441e750/src/bin/cargo/main.rs`
- `https://raw.githubusercontent.com/python/cpython/v3.15.3/Python/suggestions.c`
- `https://raw.githubusercontent.com/python/cpython/v3.15.3/Modules/_suggestions.c`
- `https://raw.githubusercontent.com/python/cpython/v3.15.3/Lib/traceback.py`
- `https://raw.githubusercontent.com/python/cpython/v3.15.3/Lib/difflib.py`
- `https://raw.githubusercontent.com/python/cpython/v3.15.3/Lib/argparse.py`
- `https://raw.githubusercontent.com/python/cpython/v3.14.11/Lib/argparse.py`
- `https://raw.githubusercontent.com/llvm/llvm-project/llvmorg-23.1.8/clang/lib/Sema/SemaLookup.cpp`
- `https://raw.githubusercontent.com/llvm/llvm-project/llvmorg-23.1.8/llvm/lib/Support/StringRef.cpp` (L88-L94: `edit_distance` keeps case)
- `https://raw.githubusercontent.com/microsoft/TypeScript/v6.0.3/src/compiler/core.ts`
- `https://raw.githubusercontent.com/git/git/v2.98.0/help.c`
- `https://raw.githubusercontent.com/git/git/v2.98.0/levenshtein.c`
- `https://raw.githubusercontent.com/clap-rs/clap/v4.6.10/clap_builder/src/parser/features/suggestions.rs`
- `https://raw.githubusercontent.com/clap-rs/clap/v4.6.10/clap_builder/src/parser/parser.rs`
- `https://raw.githubusercontent.com/clap-rs/clap/v4.6.10/clap_builder/src/error/mod.rs`
- `https://raw.githubusercontent.com/clap-rs/clap/v4.6.10/clap_builder/src/error/format.rs` (L471-L493: one name or "some similar … exist")
- `https://raw.githubusercontent.com/clap-rs/clap/v4.6.10/clap_builder/Cargo.toml` (L63: `strsim` `0.11.1`)
- `https://raw.githubusercontent.com/rapidfuzz/strsim-rs/v0.11.1/src/lib.rs`
- `https://raw.githubusercontent.com/pytest-dev/pytest/9.2.0/src/_pytest/fixtures.py`
- `https://raw.githubusercontent.com/pytest-dev/pytest/9.2.0/src/_pytest/mark/structures.py`
- `https://raw.githubusercontent.com/jestjs/jest/v30.5.2/packages/jest-validate/src/utils.ts`
- `https://raw.githubusercontent.com/jestjs/jest/v30.5.2/packages/jest-validate/src/warnings.ts` (L24: unknown config option)
- `https://raw.githubusercontent.com/jestjs/jest/v30.5.2/packages/jest-validate/src/validateCLIOptions.ts` (L43: unknown CLI option)
- `https://raw.githubusercontent.com/jestjs/jest/v30.5.2/packages/jest-validate/package.json` (L26: `leven` `^3.1.0`)
- `https://raw.githubusercontent.com/sindresorhus/leven/v3.1.0/index.js`
- purba at `f1fcc80f`: `gh api repos/kalonji-tools/purba/contents/<path>?ref=f1fcc80f` for `crates/selection/src/near.rs`, `crates/selection/src/purba_comment.rs`, `crates/selection/src/tag.rs`, `crates/config/src/lib.rs`, `crates/fixtures/src/lib.rs`

Complaints and changes:

- `curl -sS https://internals.rust-lang.org/t/18227.json` (first three posts)
- `gh pr view 108200 --repo rust-lang/rust` · `gh issue view 72553 --repo rust-lang/rust` · `gh pr view 118381 --repo rust-lang/rust`
- `gh issue view 109291 --repo rust-lang/rust` · `gh pr view 109395 --repo rust-lang/rust` · `gh api repos/rust-lang/rust/pulls/110012` (the rollup that merged it)
- `gh issue view 86170 --repo rust-lang/rust` · `gh pr view 89956 --repo rust-lang/rust`
- `gh api "repos/rust-lang/rust/commits?path=compiler/rustc_span/src/edit_distance.rs&sha=1.100.1"` and the same for `lev_distance.rs`
- `gh api "repos/python/cpython/commits?path=Python/suggestions.c&sha=v3.15.3"` · `gh api repos/python/cpython/commits/284c52da0924` · `gh api repos/python/cpython/commits/80a2a4ed7d09`
- `gh api "repos/python/cpython/issues/82711/comments" --paginate` · `gh pr view 25584 --repo python/cpython` · `gh pr view 25776 --repo python/cpython`
- `gh issue view 4660 --repo clap-rs/clap` · `gh pr view 4664 --repo clap-rs/clap` · `gh pr view 4668 --repo clap-rs/clap` · `gh api repos/clap-rs/clap/pulls/4668/files`
- `gh api "repos/rust-lang/cargo/commits?path=src/cargo/util/lev_distance.rs&sha=3acc79c0…"` · `gh pr view 10224 --repo rust-lang/cargo` · `gh pr view 11963 --repo rust-lang/cargo`
- `gh api "repos/git/git/commits?path=help.c&sha=v2.98.0"` · `gh api repos/git/git/commits/06500a029953` · `gh api repos/git/git/commits/6612b9e471a3`

Probes, run on this machine:

- `git -c help.autocorrect=0 -c alias.user1=status -c alias.user2=status -c alias.slow=status -c alias.network=status <word>`, and `-c alias.test=status` for `toast` and `tset` (git 2.54.0, with an empty `HOME`)
- `cargo --config 'alias.user1="build"' --config 'alias.user2="build"' … <word>` (cargo 1.99.0, with an empty `CARGO_HOME`)
- `rustc --edition 2024 --emit=metadata` on `let user1 = 1; let user2 = 2; … user3`, in both orders, and on `fn test(){}` with `toast(); tset();` (rustc 1.99.0)
- `nix-shell -p clang --run 'clang -fsyntax-only …'` on `int user1; … user3`, `int user1, user2; … user3`, and a C++ file calling `tset()` and `toast()` (clang 21.1.8)
- Python 3.13.13 and 3.14.7: a `NameError` and an `AttributeError` for `user3` in both orders, and `_suggestions._generate_suggestions` for `a.b`, `toast` and `tset`
- Python 3.14.7: `argparse.ArgumentParser(suggest_on_error=True)` with the same choices
- `probe.py`: the ports, with self-checks against clap's own tests, strsim's doc example, difflib's doc example and the `prinltn` tie

Assisted-by: Claude:claude-opus-5-5

