# Which characters each part of a test's id can hold, and how test runners keep a printed id typeable

This file answers [#1322](https://github.com/kalonji-tools/purba/issues/1322).
It is never merged.

## Answer

Two parts of an id can hold a character that no query can type. These parts are the test's name and the path, and a class's name breaks the record in the same way.
One such character breaks the rerun of every failure, not only of its own test: the whole of `.purba/failed.q` is refused at that column.
In a name, Python takes 1,122 to 1,140 characters that `is_word` refuses, by version.
Nearly all of them are combining marks (`Mn` and `Mc`), and they include the virama of Devanagari, so `def test_नमस्ते():` breaks the rerun.
A path on Linux can hold any byte but `/` and NUL.
Twenty-six printable ASCII characters, `::`, a name that is not UTF-8, and a name in NFD each break the rerun; purba prints a byte that is not UTF-8 as U+FFFD.
HFS+ stores every name in a decomposed form, and APFS keeps the form it was given.
Selection refuses a test in a class, but the run still writes the refused test's id to the record as a blocked test.
purba has no case of a test with inputs yet; pytest escapes a case's value to ASCII, and Go rewrites a subtest's name.
CPython and ruff's parser both read a non-ASCII name in NFKC, so purba prints the name that Python binds, not the one in the source.
No surveyed runner quotes an id in its own grammar.
Rust and Go refuse such a character in the language. nextest escapes it in its filterset. `cargo test` and Jest do nothing, and pytest does nothing for a path or a name.
No surveyed runner keeps a record of failures that a tester types: pytest and nextest keep JSON, and Jest keeps file paths. Go and `cargo test` keep none.
So purba alone meets this problem in its record, because only its record is a query.

| part of the id | what Python or the system takes | what `is_word` takes | the gap, with examples | what the rerun does today |
|---|---|---|---|---|
| path | Linux: any byte but `/` and NUL. APFS: valid UTF-8, in the form given. HFS+: UTF-16, stored decomposed | letters and numbers by Rust's `is_alphanumeric`, and `_ - . / : [ ]` | 26 printable ASCII: the space and `` !"#$%&'()*+,;<=>?@\^`{\|}~``; `::`; any non-letter, such as `·`; a byte that is not UTF-8 (printed as U+FFFD); a combining mark of NFD, such as U+0301 | refused at the column [A] (M5, and [#1308](https://github.com/kalonji-tools/purba/issues/1308)) |
| class | a Python name: `xid_start xid_continue*`, then NFKC | the same as for a path | the name's gap below, plus 23 first characters, such as `Ŀ` (NFKC `L·`) and `℘` | selection refuses the test, and the record still holds `test_cls.py::TestA·B::test_x`; refused [A] (M5) |
| name | a Python name; a test's name starts with `test`, so only `xid_continue` matters | the same | 3.12: 1,122; 3.13: 1,126; 3.14 and 3.14t: 1,140. `Mn` 1,080 to 1,093, such as U+094D DEVANAGARI SIGN VIRAMA and U+0E48 THAI CHARACTER MAI EK; `Mc` 29 or 30; `Pc` 9, such as U+203F UNDERTIE; `Po` 2 or 4, such as U+00B7 and U+30FB; `Cf` 2 from 3.13, U+200C and U+200D | refused [A] (M5, M6) |
| case | none in purba yet: [CONTEXT.md L55](https://github.com/kalonji-tools/purba/blob/a76e5924/CONTEXT.md?plain=1#L55); the spelling waits for fixtures, [the record of selection, L131](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L131) | the same | pytest's case ids hold any printable ASCII, and `\` escapes for the rest; among them, a space, `\|`, `]` and `[` are outside `is_word` | — |

| runner | version measured | refuse, escape, quote or nothing | record of failures, and is it typed? | printed id pasted back as input |
|---|---|---|---|---|
| pytest | 9.2.0, CPython 3.12.14 | **escape** a case's value to ASCII; **nothing** for a path or a name | `--lf`: JSON of node ids in `.pytest_cache`; never typed | works through the shell's quotes, but a path that holds `::` is "not found", and `--lf` drops it silently; a path that is not UTF-8 crashes the run |
| `cargo test` | 1.95.0 | **refuse** in the language (a Rust name); **nothing** in the filter | none [C] | works with `--exact`; NFD typed for an NFC name picks nothing |
| cargo-nextest | 0.9.136 | **refuse** in the language; **escape** in the filterset (`\)`, `\,`, `\u{…}`); "Filtersets do not have embedded quotes" | `-R latest`: zstd JSON lines of `{binary-id, name}`; experimental; never typed | works |
| `go test -run` | go1.26.10 | **refuse** in the language (`·` is illegal); **escape** a subtest's name (`rewrite`); **nothing** for regex characters | none | `f(1)` and `p\|q` pick wrong tests or none; Go's own escape `e​f` is refused by its regex parser |
| Jest | 30.5.2, node v24.22.3 | **nothing** | `--onlyFailures`: JSON of file paths; reruns whole files; never typed | never: the printed ` › ` is not in the name that `-t` matches |

The weighing for purba is in [section 6](#6-the-ways-for-purba-weighed-against-its-records).
Widening `is_word` to Python's own set of name characters closes the name and the class, and no other part. Only an escape in the id can name a path that is not UTF-8. Refusing, as [#1308](https://github.com/kalonji-tools/purba/issues/1308) does for a path, keeps the record a typed query, but it refuses ordinary words of Hindi or Thai in a name (judgment).

## 1. A test's name: what Python takes, and what purba reads

### 1a. The rule of each version

- **Python 3.12 and 3.13 state one grammar.** `identifier: xid_start xid_continue*`. `id_continue` adds the marks `Mn` and `Mc`, the decimal digits, the connector punctuation `Pc`, and `Other_ID_Continue` to `id_start`. "All identifiers are converted into the normal form NFKC while parsing" ([v3.12.14 L298-L322](https://github.com/python/cpython/blob/v3.12.14/Doc/reference/lexical_analysis.rst?plain=1#L298-L322); [v3.13.13 L298-L322](https://github.com/python/cpython/blob/v3.13.13/Doc/reference/lexical_analysis.rst?plain=1#L298-L322)) [A].
- **Python 3.14 restates the same sets, and adds a warning.** "Normalization is done at the lexical level only. Run-time functions that take names as *strings* generally do not normalize their arguments" ([v3.14.4 L535-L595](https://github.com/python/cpython/blob/v3.14.4/Doc/reference/lexical_analysis.rst?plain=1#L535-L595)) [A].
- **Each version reads its own Unicode data.** "Unicode categories use the version of the Unicode Character Database as included in the `unicodedata` module" ([v3.14.4 L597-L598](https://github.com/python/cpython/blob/v3.14.4/Doc/reference/lexical_analysis.rst?plain=1#L597-L598)) [A]. Measured: 3.12.14 has 15.0.0, 3.13.13 has 15.1.0, and 3.14.4 and 3.14.7t have 16.0.0 (M2) [A].
- **CPython checks the raw name, then normalizes it.** The lexer's `verify_identifier` scans the raw text with `_PyUnicode_ScanIdentifier` ([lexer.c L364-L382](https://github.com/python/cpython/blob/v3.14.4/Parser/lexer/lexer.c#L364-L382)) [A]. `_PyPegen_new_identifier` then calls `unicodedata.normalize("NFKC", …)` on a name that is not ASCII ([pegen.c v3.12.14 L542-L580](https://github.com/python/cpython/blob/v3.12.14/Parser/pegen.c#L542-L580); [v3.14.4 L502-L540](https://github.com/python/cpython/blob/v3.14.4/Parser/pegen.c#L502-L540)) [A].
- **`str.isidentifier` agrees with the parser at every code point.** For each of the 1,112,064 code points that are not surrogates, `ast.parse("def test_a{c}b(): pass")` succeeded exactly when `("a"+c+"b").isidentifier()` was true, in all four builds (M2: `isidentifier_disagree_count` 0) [A].

### 1b. Which form purba reads

- **ruff's parser normalizes as CPython does.** purba pins `ruff_python_parser = "=0.0.23"` ([Cargo.toml L21](https://github.com/kalonji-tools/purba/blob/a76e5924/Cargo.toml#L21)) [A].
  - Its lexer flags a name that holds a character outside ASCII ([lexer.rs L684-L693](https://docs.rs/crate/ruff_python_parser/0.0.23/source/src/lexer.rs#L684-L693)) [A].
  - Its parser then interns `text.nfkc()` for such a name ([parser/mod.rs L418-L441](https://docs.rs/crate/ruff_python_parser/0.0.23/source/src/parser/mod.rs#L418-L441)) [A].
  - Its own test checks that `𝒞` parses as `C` ([parser/tests.rs L65-L73](https://docs.rs/crate/ruff_python_parser/0.0.23/source/src/parser/tests.rs#L65-L73)) [A].
- **ruff takes a name by XID, from Unicode 17.0.0.** It uses `unicode_ident::is_xid_start` and `is_xid_continue` ([lexer.rs L1539-L1556](https://docs.rs/crate/ruff_python_parser/0.0.23/source/src/lexer.rs#L1539-L1556)) [A]. `Cargo.lock` pins `unicode-ident` 1.0.24, whose data is 17.0.0, and `unicode-normalization` 0.1.26, whose data is 18.0.0 ([tables.rs L12](https://docs.rs/crate/unicode-ident/1.0.24/source/src/tables.rs#L12)) [A]. CPython's data is older (15.0.0 to 16.0.0), so ruff may take a newer character that CPython refuses. purba compiles each module with CPython too, so ruff's wider set adds no test (judgment).
- **purba prints the NFKC form, and the record holds it.** `def test_ﬁx():` printed as `test_lig.py::test_fix`, and the rerun of the record ran it (M5, `lig`) [A].
- **purba does not normalize a typed query.** `purba 'test_lig.py::test_ﬁx'` → `invocation error: test_lig.py::test_ﬁx names no test; the nearest is test_lig.py::test_fix`, exit 3 (M5) [A]. Python behaves the same: it normalizes only at the lexical level (1a).
- **NFKC can bring a refused character into a name that held none.** `ŀ` (U+0140) is a letter that `is_word` takes. NFKC turns it into `l·`, so `def test_ŀx():` printed `test_ldot.py::test_l·x`, and the rerun was refused at column 21 (M5, `ldot`) [A].

### 1c. The characters that Python takes and `is_word` refuses

`is_word` is `c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '[' | ']')` ([query lib.rs L192-L195](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/query/src/lib.rs#L192-L195)) [A].
`is_alphanumeric` is the `Alphabetic` property or a number category: decimal digits, `Nl` or `No` ([core char methods.rs L1032-L1060](https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/char/methods.rs#L1032-L1060)) [A].
The toolchain that purba pins, `nightly-2026-11-23` (rustc 1.102.0-nightly 137d1d494), reports `char::UNICODE_VERSION` 18.0.0. Under it, 161,946 code points pass `is_word` (M1) [A].

The table counts the characters that may follow `test` in a name, before NFKC, by general category (M3) [A].

| Python | abiflags | Unicode | code points taken after the first | refused by `is_word` | by category |
|---|---|---|---|---|---|
| 3.12.14 | none | 15.0.0 | 139,463 | **1,122** | `Mn` 1,080, `Mc` 29, `Pc` 9, `Po` 2, `Sm` 1, `So` 1 |
| 3.13.13 | none | 15.1.0 | 140,089 | **1,126** | `Mn` 1,080, `Mc` 29, `Pc` 9, `Po` 4, `Cf` 2, `Sm` 1, `So` 1 |
| 3.14.4 | none | 16.0.0 | 144,522 | **1,140** | `Mn` 1,093, `Mc` 30, `Pc` 9, `Po` 4, `Cf` 2, `Sm` 1, `So` 1 |
| 3.14.7 | `t` | 16.0.0 | 144,522 | **1,140** | the same as 3.14.4 |

- **The sum of each row is its total.** For example, 1,080 + 29 + 9 + 2 + 1 + 1 = 1,122 [A].
- **Examples beyond U+00B7, from the probes** (M3, M4) [A]:
  - `Mn`: U+094D DEVANAGARI SIGN VIRAMA, U+093C DEVANAGARI SIGN NUKTA, U+09CD BENGALI SIGN VIRAMA, U+0BCD TAMIL SIGN VIRAMA, U+0E48 THAI CHARACTER MAI EK, U+0E4C THAI CHARACTER THANTHAKHAT, U+0301 COMBINING ACUTE ACCENT, U+3099 COMBINING KATAKANA-HIRAGANA VOICED SOUND MARK.
  - `Mc`: U+0F3E TIBETAN SIGN YAR TSHES, U+1B44 BALINESE ADEG ADEG.
  - `Pc`: U+203F UNDERTIE, U+2040 CHARACTER TIE, U+2054 INVERTED UNDERTIE, U+FE33 PRESENTATION FORM FOR VERTICAL LOW LINE.
  - `Po`: U+00B7 MIDDLE DOT, U+0387 GREEK ANO TELEIA; from 3.13, U+30FB KATAKANA MIDDLE DOT and U+FF65 HALFWIDTH KATAKANA MIDDLE DOT.
  - `Cf`, from 3.13: U+200C ZERO WIDTH NON-JOINER, U+200D ZERO WIDTH JOINER. Both are invisible.
  - `Sm`: U+2118 SCRIPT CAPITAL P. `So`: U+212E ESTIMATED SYMBOL.
- **Not every mark is refused.** A mark that carries `Alphabetic` passes. Four of the 4 checked pass: U+093F DEVANAGARI VOWEL SIGN I, U+0E31 THAI CHARACTER MAI HAN-AKAT, U+05B4 HEBREW POINT HIRIQ and U+064B ARABIC FATHATAN pass `is_word` (M4) [A]. So `test_สวัสดี`, `test_ภาษาไทย`, `test_உணவு` and `test_café` pass. `test_नमस्ते` and `test_क्षमा` fail at U+094D (M4) [A].
- **NFKC moves the count by one, in the context `test_a?b`.** After NFKC, 1,121, 1,125, 1,139 and 1,139 characters give a name that `is_word` refuses (M2) [A].
  - 24 refused characters become accepted, such as U+FF3F FULLWIDTH LOW LINE, which becomes `_`.
  - 23 accepted characters become refused: 19 `Lo` (such as U+0958 DEVANAGARI LETTER QA, which becomes क and a nukta), U+013F and U+0140 (which become `L·` and `l·`), and U+FF9E and U+FF9F (which become U+3099 and U+309A).
  - A combining mark composes with some letters before it, so the count after NFKC depends on the letter before (judgment). U+0301 after `a` gives `á`, which passes.
- **The 3.13 change came from Unicode 15.1.** 3.13 adds U+30FB, U+FF65, U+200C and U+200D. Each is taken by 3.13.13 and refused by 3.12.14 (M3, M4) [A]. That Unicode 15.1 added them to `ID_Continue` is from memory of UAX #31, and I did not open it [B].

### 1d. What purba does with such a name

On a wheel of [`9035a919`](https://github.com/kalonji-tools/purba/commit/9035a919), with CPython 3.12.14 on Linux, in a git project with `[tool.purba]` and a failing `test_x` in `test_ok.py` (M5, M6) [A]:

```text
$ cat test_hi.py
def test_नमस्ते():
    assert 1 == 2
$ purba
test_hi.py::test_नमस्ते failed
test_ok.py::test_x failed
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q
$ purba @.purba/failed.q
purba: invocation error: .purba/failed.q: column 21: expected &, | or the end of the query
exit 3
```

The lines of each assert are left out above. The same run with `def test_b́():` (`b`, then U+0301) printed `test_mark.py::test_b́`, and the rerun was refused at column 21. With `def test_a·b():` the rerun was refused at column 20, as [#1323](https://github.com/kalonji-tools/purba/issues/1323) shows at `5b656606` (M5).

## 2. A class

- **Selection refuses a test in a class, and its line names the class.** "Its refused line names the test as `path::Class::method`" ([a test returns nothing…, L93](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L93)) [A].
- **The refused test goes to the record.** The record "holds the id of each case that failed or raised and of each blocked test" ([the record of selection, L119](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L119)) [A]. A [blocked test](https://github.com/kalonji-tools/purba/blob/a76e5924/CONTEXT.md?plain=1#L45-L47) is one "that an error kept from running" [A].
- **So a class's name reaches the record, and breaks it** (M5, `cls`) [A]:

  ```text
  $ purba
  test_cls.py::TestA·B::test_x project error: purba cannot call a method of a class
  test_ok.py::test_x failed
  …
  2 cases: 1 failed, 1 blocked; 1 project error
  rerun 1 failed, 1 blocked: purba @.purba/failed.q
  exit 1
  $ cat .purba/failed.q
  test_cls.py::TestA·B::test_x | test_ok.py::test_x
  $ purba @.purba/failed.q
  purba: invocation error: .purba/failed.q: column 19: expected &, | or the end of the query
  exit 3
  ```

- **A class's name can also start with a refused character.** In the first position, 23 characters that Python takes give a name that `is_word` refuses after NFKC: 19 `Lo`, U+013F, U+0140, U+2118 and U+212E. The count is the same in all four builds (M2) [A].

## 3. The path

### 3a. What each system takes

- **POSIX: a filename is bytes.** "A sequence of bytes consisting of 1 to {NAME_MAX} bytes used to name a file. The bytes composing the name shall not contain the <NUL> or <slash> characters" ([IEEE Std 1003.1-2024, 3.146](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html)) [A]. The portable set is only `A-Z a-z 0-9 . _ -` (3.265) [A]. Linux follows the bytes rule: the run below made `test_\xff.py` (M5) [A].
- **APFS: valid UTF-8, in the form given.** "APFS accepts only valid UTF-8 encoded filenames for creation, and preserves both case and normalization of the filename on disk". It is "normalization-insensitive", so "a filename can be found with any of its normalization variants" ([Apple File System Guide, FAQ](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html), retired in 2018) [B: the page is old, and I could not run macOS].
- **HFS+: decomposed.** "HFS Plus stores strings fully decomposed and in canonical order" ([TN1150, HFS Plus Names](https://developer.apple.com/library/archive/technotes/tn/tn1150.html)) [B]. So a file named `test_é.py` lists as `test_e` + U+0301 + `.py` on HFS+ (judgment from the note).
- **purba prints a path through `Path::display`, which is lossy.** `TestId`'s `Display` writes `self.path.display()` ([selection lib.rs L125-L133](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/lib.rs#L125-L133)) [A]. Stage one matches a file's name on its bytes, so a name that is not UTF-8 is still a test file ([pattern.rs L37-L50](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/pattern.rs#L37-L50)) [A].

### 3b. What purba prints for each

On the same wheel, with a failing `test_x` in the named file and in `test_ok.py` (M5) [A]:

| file on disk (bytes) | purba prints | the record's bytes for it | `purba @.purba/failed.q` | typed by hand |
|---|---|---|---|---|
| `test_\xff.py` (not UTF-8) | `test_�.py::test_x failed` | `357 277 275` (U+FFFD) | refused at column 27, exit 3 | no key gives byte `\xff` through a query |
| `test_e\xcc\x81.py` (NFD) | `test_é.py::test_x failed` | `e 314 201` | refused at column 7, exit 3 | NFC `purba 'test_é.py'` → `test_é.py names no test; the nearest is test_é.py`, exit 3: the two names look the same |
| `test_\xc3\xa9.py` (NFC) | `test_é.py::test_x failed` | `303 251` | runs both failures, exit 1 | NFD `purba 'test_é.py'` → `column 7: expected &, \| or the end of the query`, exit 3 |
| `test_a b.py` | `test_a b.py::test_x failed` | a space | refused at column 8, exit 3 | — ([#1308, correction 2](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273590496), at `95f51b82`) |
| `test_a::b.py` | `test_a::b.py::test_x failed` | `::` twice | `test_a::b.py::test_x names no test; the nearest is test_ok.py`, exit 3 | — ([#1308, the spec correction](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273175685), at `95f51b82`) |

- **The test in the file that is not UTF-8 runs.** CPython imported it, and it failed as written (M5) [A].
- **On macOS, I could not establish what purba prints.** APFS keeps the form that the tool which made the file wrote. HFS+ gives NFD. So a file made in NFD, or any accented file on HFS+, would print as the NFD row (judgment) [C]. Whether `canonicalize` on APFS returns the stored form or the typed form, so whether the NFC query of the NFD row then names the file, I could not establish [C].
- **The path gap in ASCII is 26 characters.** Of the 95 printable ASCII characters, `is_word` refuses `` !"#$%&'()*+,;<=>?@\^`{|}~`` and the space (M1) [A]. Each is legal in a Linux filename (3a).

## 4. Cases

- **purba names no case of a test with inputs yet.** "A test with no inputs is one case, under the test's own name" ([CONTEXT.md L55](https://github.com/kalonji-tools/purba/blob/a76e5924/CONTEXT.md?plain=1#L55)) [A]. The record's id table shows `tests/test_a.py::test_add::<case>` "when the AST names it" ([L96](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L96)), and leaves "how an id spells a case" to fixtures ([L131](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L131)) [A].
- **pytest escapes a case's id to printable ASCII by default.**
  - A `str` or `bytes` value, and an explicit `pytest.param(..., id=...)`, go through `ascii_escaped` ([python.py L994-L1016](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L994-L1016), [L1101-L1120](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L1101-L1120)) [A].
  - `ascii_escaped` writes `unicode_escape`, then `\t`, `\r`, `\n` and `\xNN` for each other control character ([compat.py L189-L217](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/compat.py#L189-L217)) [A].
  - A number, `None`, an enum or a value with `__name__` gives `str(val)` or its name. Any other value gives the argument's name and its index, such as `v6` ([python.py L1101-L1120](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L1101-L1120), [L1137-L1140](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L1137-L1140)) [A].
  - A duplicate id gets a numeric suffix ([L965-L980](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L965-L980)) [A].
- **The option that turns the escape off names its cost.** `disable_test_id_escaping_and_forfeit_all_rights_to_community_support`: "pytest by default escapes any non-ascii characters used in unicode strings for the parametrization because it has several downsides" ([reference.rst L1483-L1493](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L1483-L1493)) [A]. The page does not list the downsides [A].
- **Measured ids** (M7) [A]: the values `"a b"`, `"é"`, `"a::b"`, `"x]y"`, `"a[b"` and `"t\tab"`, and `pytest.param(0, id="a b·c")` and `pytest.param(1, id="p|q")`, printed as:

  ```text
  test_p.py::test_p[a b]   test_p.py::test_p[\xe9]   test_p.py::test_p[a::b]   test_p.py::test_p[x]y]
  test_p.py::test_p[a[b]   test_p.py::test_p[t\tab]  test_p.py::test_p[a b\xb7c]  test_p.py::test_p[p|q]
  ```

  So a pytest case id holds any printable ASCII. It holds a space, `|`, `[`, `]` and `::`, and `\` begins an escape.
- **Go rewrites a subtest's name; Jest prints a title raw.** Go turns a space into `_`, a non-printable rune into its Go escape, and a duplicate into `#01`. Jest prints any string, tabs included, and a newline breaks its line (section 5) [A].

## 5. Other runners

### 5a. pytest

pytest 9.2.0 on CPython 3.12.14, `uvx --python 3.12.14 --from pytest==9.2.0 pytest` (M7, M8) [A].

| case | printed node id | `lastfailed` holds | `--lf` | the printed id as an argument |
|---|---|---|---|---|
| `def test_a·b()` | `test_dot.py::test_a·b` | `"test_dot.py::test_a·b": true` | reruns both | selects it |
| `test_a b.py` | `test_a b.py::test_x` | the same text | reruns both | selects it, in the shell's quotes |
| `test_a::b.py` | `test_a::b.py::test_x` | the same text | **reruns only `test_ok.py`, and says nothing** | `ERROR: file or directory not found: test_a::b.py::test_x`, exit 4 |
| `test_\xff.py` | none | no file is written | — | — |
| `test_e\xcc\x81.py` (NFD) | `test_é.py::test_x` | the same text | reruns both | NFC typed → `file or directory not found`, exit 4 |
| each case of 4 | as in section 4 | each id, JSON-escaped (`"test_p[\\xe9]"`) | reruns all 9 | each of the 8 selects its case, `[a::b]` and `[x]y]` included |

- **A file that is not UTF-8 crashes the run at its end.** pytest printed `FF`, then a traceback that ends in `cacheprovider.py`, line 487, `config.cache.set("cache/nodeids", …)`: `UnicodeEncodeError: 'utf-8' codec can't encode character '\udcff' in position 34: surrogates not allowed`. It printed no summary, and the exit was 1 (M8) [A].
- **pytest splits an argument at its first `[`, then at each `::`.** `base, squacket, rest = arg.partition("[")`, then `strpath, *parts = base.split("::")` ([main.py L1155-L1158](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/main.py#L1155-L1158)) [A]. So `::` and `]` inside a case are safe, and `::` in a path is not.
- **`--lf` matches by `NodeId`, which splits at the first `::`.** It parses each saved key with `NodeId.parse` and keeps an item when `item.id in self.lastfailed` ([cacheprovider.py L332-L335, L391](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/cacheprovider.py#L332-L391)). `parse` takes the path as the text before the first `::` ([nodeid.py L41-L57](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/nodeid.py#L41-L57)) [A]. That this is why `test_a::b.py` drops out of `--lf` is a judgment from these lines.
- **pytest's `-k` takes almost the characters of `is_word`.** Its grammar is `ident: (\w|:|\+|-|\.|\[|\]|\\|/)+` ([expression.py L10](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/expression.py#L10), [L114](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/expression.py#L114)) [A]. `-k 'test_a·b'` → `ERROR: Wrong expression passed to '-k': test_a·b: at column 7: unexpected character "·"` (M8) [A]. `\` is in the set, so `-k 'test_p[\xe9]'` selects the escaped case (M7) [A].
- **pytest's record is never typed.** The tester runs `--lf`. A node id that the tester types is an argument of the shell, so the shell's quotes carry a space (M7) [A].

### 5b. `cargo test`, cargo-nextest, `go test -run` and Jest

These rows come from one forked session of this research, run on 2026-11-30. Its raw output is under `$S` (Appendix A).

| runner | version measured | source read | what the id can hold | refuse, escape, quote or nothing | record of failures | sources | runs |
|---|---|---|---|---|---|---|---|
| `cargo test` (libtest) | cargo and rustc 1.95.0 | rust 1.100.1; reference `b122dbbf` | the module path, `::`, then a Rust identifier: XID_Start or `_`, then XID_Continue; the compiler stores names in NFC. No space, `(` or `/` | **refuse** in the language; **nothing** in the filter: a substring, or the exact bytes with `--exact` | none [C] | [identifiers.md L4-L60](https://github.com/rust-lang/reference/blob/b122dbbf524f95f75fd2cc2966fe26bd37aa8b04/src/identifiers.md?plain=1#L4-L60); [test/src/lib.rs L525-L540](https://github.com/rust-lang/rust/blob/1.100.1/library/test/src/lib.rs#L525-L540); [cli.rs L89](https://github.com/rust-lang/rust/blob/1.100.1/library/test/src/cli.rs#L89) | R1–R5 |
| cargo-nextest | 0.9.136 | cargo-nextest-0.9.152 | the libtest name, printed after the binary id and a space | **escape** in the filterset: `\)`, `\,`, `\/`, `\\`, `\u{…}`; "Filtersets do not have embedded quotes"; `-- --exact` also works | recording, experimental since 0.9.123: `-R latest` reruns failed, cancelled and new tests. zstd JSON lines keyed `{"binary-id","name"}`; never typed | [filtering reference.md L113-L185](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/nextest-filtering/reference.md?plain=1#L113-L185); [filtersets/reference.md L29](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/filtersets/reference.md?plain=1#L29); [selecting.md L30-L78](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/selecting.md?plain=1#L30-L78); [record index.md L1-L42](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/features/record-replay-rerun/index.md?plain=1#L1-L42); [rerun.md L9-L15](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/site/src/docs/features/record-replay-rerun/rerun.md?plain=1#L9-L15) | N1–N8 |
| `go test -run` | go1.26.10 | go1.27.4 | a test function: `Test`, then letters, decimal digits and `_`; not normalized. A subtest: any string, rewritten | **refuse** in the language; **escape** a subtest's name (`rewrite`, which also runs on each `-run` element); **nothing** for regex characters | none: Go caches only successful results; `-failfast` is its only failure flag | [go_spec.html L81-L88](https://github.com/golang/go/blob/go1.27.4/doc/go_spec.html#L81-L88); [testing/match.go L136-L147, L168-L214, L220-L251, L282-L317](https://github.com/golang/go/blob/go1.27.4/src/testing/match.go#L136-L317); [cmd/go test.go L120](https://github.com/golang/go/blob/go1.27.4/src/cmd/go/internal/test/test.go#L120) | G0–G7 |
| Jest | 30.5.2, node v24.22.3 | v30.5.2 | any string, in a test title and a describe title; `test.each` builds titles with `%s %p %j %# %$` or `$variable` | **nothing**: `-t` is `new RegExp(pattern, 'i')` against the names joined by `' '`; the printed line joins them by `' › '` | `--onlyFailures`: `perf-cache-<id>` maps each absolute **file** path to `[0 or 1, ms]`; reruns whole files; never typed | [CLI.md L319-L321, L506-L514](https://github.com/jestjs/jest/blob/v30.5.2/docs/CLI.md?plain=1#L319-L514); [eventHandler.ts L258-L260](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-circus/src/eventHandler.ts#L258-L260); [utils.ts L421-L432](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-circus/src/utils.ts#L421-L432); [jest-test-sequencer index.ts L219-L249](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-test-sequencer/src/index.ts#L219-L249); [GlobalAPI.md L238-L256](https://github.com/jestjs/jest/blob/v30.5.2/docs/GlobalAPI.md?plain=1#L238-L256) | J1–J7 |

**`cargo test`**
- **Rust takes `·` in a name.** `fn test_a·b()` compiled with no warning, and failed as `tests::test_a·b` (R1) [A].
- **Rust stores a name in NFC.** "Identifiers are normalized using Normalization Form C" ([identifiers.md L57-L60](https://github.com/rust-lang/reference/blob/b122dbbf524f95f75fd2cc2966fe26bd37aa8b04/src/identifiers.md?plain=1#L57-L60)) [A]. The source spelled `fn café` in NFD, and the printed name held NFC (R1b) [A].
- **The filter compares bytes.** `cargo test -- --exact 'tests::café'` in NFC ran 1 test; in NFD it ran 0, `4 filtered out` (R4, R5). The code is `test_name == filter` or `test_name.contains(filter)` ([lib.rs L531-L535](https://github.com/rust-lang/rust/blob/1.100.1/library/test/src/lib.rs#L531-L535)) [A].
- **The printed id selects its test with `--exact`** (R2). Without `--exact`, `test_ok` also picks `test_ok_more` (R3) [A].

**cargo-nextest**
- **The pasted name selects exactly its test** in three forms: `-E 'test(=tests::test_a·b)'`, `-- --exact 'tests::test_a·b'`, and the escaped `-E 'test(=tests::test_a\u{b7}b)'`. Each ran `1 test … (3 tests skipped)` (N2–N4) [A].
- **An unescaped `)` is refused.** `-E 'test(=a)b)'` → `error: expected end of expression … unparsed input` (N5) [A]. "All other escape sequences are invalid" ([reference.md L148-L183](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/nextest-filtering/reference.md?plain=1#L148-L183)) [A].
- **The rerun reads a store.** `cargo nextest run -R latest` → `Starting 3 tests across 1 binary (1 test skipped that already passed)`, exit 100 (N6). The store's log holds `"test-instance":{"binary-id":"proj","name":"tests::test_ok"}` (N7, N8) [A]. That the rerun never parses an id from text is a judgment.

**`go test -run`**
- **Go refuses `·`.** `func TestA·b` → `illegal character U+00B7 '·'` (G1) [A]. `TestΑλφα` compiles, and `-run 'TestΑλφα'` selects it (G2, G3) [A].
- **Go escapes a subtest's name before it prints it, and escapes the pattern the same way** ([match.go L136-L147, L282-L317](https://github.com/golang/go/blob/go1.27.4/src/testing/match.go#L282-L317)) [A]. `"a b"` prints `a_b`, `"tab\there"` prints `tab_here`, a second `"dup"` prints `dup#01`, `"c\x01d"` prints `c\x01d`, and a zero-width space prints `e​f` (G2, G6). `-run 'TestX/a b'` and `'TestX/a_b'` both select `TestX/a_b` (G3) [A].
- **Four printed ids select exactly their test:** `TestX/a·b`, `TestX/a::b`, `TestX/tab_here` and `TestX/dup#01` (G3) [A].
- **Others select too much, nothing, or are refused.** `TestX/dup` also picks `dup#01`. `TestX/p|q` splits at `|` and picks 3 subtests. `TestX/f(1)` → `testing: warning: no tests to run`. The printed `TestY/c\x01d` picks nothing, and the printed `TestY/e​f` → `invalid regexp … invalid escape sequence: \u` (G3, G7, go3) [A].

**Jest**
- **A title is any string, and prints raw.** `suite › a·b`, `suite › f(1) [x] a::b x/y` and `case p|q` print as written (J1) [A].
- **The printed id never selects its own test.** `-t 'suite › a·b'` → `Tests: 9 skipped, 9 total` (J5) [A]. `-t 'suite a·b'` selects it. `-t 'suite f(1) [x] a::b x/y'` selects nothing, because it is a regex. `-t 'suite a b'` also picks `a b c` (J2) [A].
- **`--onlyFailures` reruns whole files.** The record held `{"/abs/t/ok.test.js":[0,144],"/abs/t/a.test.js":[0,25]}`, and the rerun gave `7 failed, 2 passed, 9 total`, so 2 passing tests reran (J3, J4) [A].

### 5c. What the five runners share

- **None quotes an id in its own grammar.** That is 5 of 5. nextest's docs say so outright (5b) [A]. pytest's `-m` has string literals, but only for the values of keyword arguments ([expression.py L13](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/expression.py#L13)) [A].
- **Each typed id rides in one shell argument.** A space needs the shell's quotes in pytest, cargo, nextest, Go and Jest. purba needs them too for `|` and `&`, so a typed query is quoted already (judgment).
- **Three escape somewhere:** pytest a case's value, Go a subtest's name, and nextest a filterset's string [A].
- **No record of failures is a query.** pytest and nextest key on the id inside JSON. Jest keys on the file. Go and `cargo test` keep none [A]. [The record of selection, L120](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L120) names this difference as purba's choice [A].

## 6. The ways for purba, weighed against its records

The issue names four ways. A fifth, widening `is_word`, follows from 1c: the gap in a name is the part of `xid_continue` that is neither `Alphabetic` nor a number. Each way is named for what it does, with what it would print.

| way | `test_a·b` | class `TestA·B` | path: space, `::`, punctuation | path: not UTF-8 | path: NFD |
|---|---|---|---|---|---|
| refuse, as #1308 does for a path | closed | closed only if the refused id leaves the record | closed (#1308) | closed: U+FFFD is refused (judgment) | closed, by refusing the file |
| widen `is_word` to Python's name characters | closed | closed | open | open | closed: U+0301 is in XID_Continue |
| escape in the id | closed | closed | closed | closed: the only way that names the bytes | closed |
| quote in the grammar | closed | closed | closed | open, unless the quotes take escapes | closed |
| keep and disclose | open | open | open | open | open |

### Refuse a name that holds a character that no id can hold

```text
test_hi.py::test_नमस्ते project error: [unnamed-name] the name holds "्", which an id cannot hold; rename the test
```

- **Meets** [L120](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L120): each id that the record holds can be typed. It is the rule of #1308, applied to a second part.
- **Breaks** [L119](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L119), unless the record leaves the refused id out. A refused test is blocked, and the record "holds the id of … each blocked test". Section 2 measured exactly this for a class.
- **Cost:** 1,122 to 1,140 characters. They include the virama of Devanagari, Bengali and Tamil, and the tone marks of Thai, so ordinary words in those scripts become illegal test names (M4). On HFS+, a file that the tester named `test_é.py` is refused, because the disk gives it back in NFD (judgment from 3a).

### Widen `is_word` to the characters of a Python name

```rust
fn is_word(c: char) -> bool {
    c.is_alphanumeric()
        || unicode_ident::is_xid_continue(c)
        || matches!(c, '_' | '-' | '.' | '/' | ':' | '[' | ']')
}
```

- **Meets** L120 for each name and each class: the printed id is the name that Python binds, and `is_word` takes each of its characters. The grammar's own characters (`& | ! ( ) @` and the space) are not in XID_Continue, so no term changes its meaning (judgment). `unicode-ident` 1.0.24 is already in `Cargo.lock` (1b) [A].
- **Leaves** [L104](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L104) as it is. It reads a bare word of "letters, digits, `_` and `-`" as an id or an alias, and its check is its own, apart from `is_word` ([selection query.rs L425-L428](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/query.rs#L425-L428)). A word with a mark is then read only as an id (judgment).
- **Leaves open** each path character that is not a name character: the space, `::`, the 26 ASCII characters, and U+FFFD. #1308 still refuses those.
- **Cost:** U+200C and U+200D are invisible, so their id can be copied but not read (M3). The Unicode data of Rust (18.0.0), `unicode-ident` (17.0.0) and CPython (15.0.0 to 16.0.0) differ. UAX #31 keeps XID_Continue stable, so a newer table only adds characters (from memory; I did not open UAX #31) [B].
- **Not in the issue's list.** The measurement of 1c suggested it.

### Escape the character in the printed id

```text
test_dot.py::test_a\u{b7}b failed
test_\xff.py::test_x failed
```

- **Meets** L120 for every part. Only an escape can name a path whose bytes are not UTF-8.
- **Breaks** the habit of the record of a tester's run: "An escaped reason is hard to read" ([L25](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L25)), and "purba does not escape a backslash" ([L90](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L90)). Both lines speak of a reason, not an id. An escape in the id must escape `\` too, or `test_a\u{b7}b` cannot be told from a name that holds those characters (judgment).
- **Cost:** `is_word` gains `\`, `{` and `}`, and selection un-escapes before it compares. The id of `test_a·b` no longer reads as the `def`. pytest escapes only a case's value, never a name or a path; Go escapes only a subtest's name (section 5) [A].

### Quote the id in the grammar

```text
$ purba '"test_a b.py"::test_x'
```

- **Ruled out for #1308 by the person who decides**, in a terminal session on 2026-11-30, as [#1322](https://github.com/kalonji-tools/purba/issues/1322) says. No location on GitHub holds the ruling, so it is unmeasured.
- **Meets** L120 for every part but a path that is not UTF-8.
- **Breaks** nothing in a record that I found. [The considered option of L40](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L40) lost because "the tester copies a long query and quotes it". That is the shell's quotes, not the grammar's [A].
- **Cost:** two layers of quotes on the command line, and a `"` in a path needs an escape anyway (judgment). None of the 5 runners does it (5c) [A]. [L144](https://github.com/kalonji-tools/purba/blob/a76e5924/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L144): "purba owns the defects of its own grammar".

### Keep the id, and disclose that the rerun refuses it

```text
**A test whose name holds `·` runs, and `purba @.purba/failed.q` refuses every failure.**
```

- **Breaks** L120, and the "done when" of [#1323](https://github.com/kalonji-tools/purba/issues/1323).
- **A variant keeps the record a query:** it writes only the ids that a query can hold, and names the rest below the count:

  ```text
  rerun 1 failed: purba @.purba/failed.q
  not in the rerun, no query can name it: test_dot.py::test_a·b
  ```

  This meets L120 for the ids the record holds, and breaks L119's "each". pytest's `--lf` does the same for `test_a::b.py`, but says nothing (5a) [A].

## 7. What I could not establish, and what rests on judgment

- **macOS was not run.** What purba prints for a file in NFD on APFS or HFS+, and whether a typed NFC query then names it, is [C]. The Apple pages I cite are archived; the APFS one is from 2018 [B].
- **The Unicode 15.1 change and the stability of XID_Continue** come from memory of UAX #31, not from the text [B].
- **The runners were measured at older versions than the sources read.** I ran nextest 0.9.136, go1.26.10 and rustc 1.95.0. I read 0.9.152, go1.27.4 and 1.100.1. I did not diff the cited lines between them [B].
- **`cargo test` has no record of failures.** Only `cli.rs` was read for this [C]. No NFD probe ran for Go or Jest [C].
- **Judgments:**
  - Why pytest's `--lf` drops `test_a::b.py` (5a).
  - That #1308's rule would refuse a path that is not UTF-8 by its U+FFFD (6).
  - That widening `is_word` changes no term's meaning (6).
  - That an escape must also escape `\` (6).
  - The example lines in section 6 are drafts, not output.

## Appendix A. Commands

All ran on 2026-11-30.
`$P` is `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/111999e8-0c2f-4998-b5ac-6a9c52bc038c/scratchpad/probe1322`, and `$S` is `…/scratchpad/runners`, in the same folder.
The wheel is `mise run build` in a worktree of `9035a919`, with its own `CARGO_TARGET_DIR`. `9035a919` changes no file of `crates/query`, `crates/selection` or `crates/parsing` after `a76e5924` (`git diff a76e5924 9035a919 --stat`).

| key | command |
|---|---|
| M1 | `mise exec -- rustc -O -o $P/isword $P/isword.rs && $P/isword > $P/isword.txt`, in the worktree, so the pinned `nightly-2026-11-23`; `isword.rs` copies `is_word` and prints each code point it takes, and `char::UNICODE_VERSION` |
| M2 | `python -I names.py isword.txt names-<v>.json`, for each code point `c` that is not a surrogate: `ast.parse("def test_a{c}b(): pass")` and `ast.parse("class {c}b: pass")`, then `is_word` on the parsed name; under `mise exec python@3.12`, `uv run --no-project --python 3.13.13`, `uv run --no-project --python 3.14.4`, and `mise exec python@3.14` (3.14.7, free-threaded). `mise exec python@3.13` failed to build: `make: command not found` |
| M3 | `python -I offending.py isword.txt`, the same four builds: each `c` with `("a"+c+"b").isidentifier()` that `is_word` refuses, by `unicodedata.category`; output in `$P/offending.log` |
| M4 | `mise exec python@3.12 -- python -I marks.py isword.txt`; output in `$P/marks.log` |
| M5 | `bash $P/purba.sh $P/venv312`, where `venv312` is `mise exec python@3.12 -- python -m venv` with the wheel installed; each case is its own git project under `$P/proj/`, with `GIT_CONFIG_GLOBAL=/dev/null`; output in `$P/purba.log` |
| M6 | the same, by hand, for `$P/proj/hindi`; output in `$P/hindi.log` |
| M7 | `bash $P/pytest.sh`: `uvx --python 3.12.14 --from pytest==9.2.0 pytest -q -rf`, then `--lf`, then each printed id as an argument; output in `$P/pytest.log` |
| M8 | in `$P/pyproj/nonutf8`, the same pytest with no filter on its output; in `$P/pyproj/dot`, `-k 'test_a·b'` |
| S1 | `curl -sfL https://raw.githubusercontent.com/python/cpython/<tag>/<path>` for `Doc/reference/lexical_analysis.rst` at `v3.12.14`, `v3.13.13`, `v3.14.4`; `Parser/pegen.c` at `v3.12.14` and `v3.14.4`; `Parser/lexer/lexer.c` at `v3.14.4` |
| S2 | `~/.cargo/registry/src/*/ruff_python_parser-0.0.23/src/{lexer.rs,parser/mod.rs,parser/tests.rs,parser/expression.rs}`, `unicode-ident-1.0.24/src/tables.rs`, `unicode-normalization-0.1.26/src/tables.rs`; the versions from purba's `Cargo.lock` |
| S3 | `curl -sfL https://raw.githubusercontent.com/pytest-dev/pytest/9.2.0/<path>` for `src/_pytest/{python,compat,main,cacheprovider,nodeid,mark/expression}.py` and `doc/en/{reference/reference,how-to/parametrize,how-to/usage}.rst` |
| S4 | `curl -sfL https://raw.githubusercontent.com/rust-lang/rust/1.100.1/library/core/src/char/methods.rs` |
| S5 | the pages of POSIX (XBD chapter 3), Apple's APFS FAQ and TN1150, read through a fetch tool |
| R1–R5, N1–N8 | `nix-shell -p cargo rustc cargo-nextest --run "bash $S/rs.sh"`, with `HOME`, `CARGO_HOME`, `CARGO_TARGET_DIR` and `XDG_CACHE_HOME` under `$S/rs`; failing tests `tests::{test_a·b, café (NFD in the source), test_ok}`, passing `test_ok_more`; recording through `--user-config-file $S/rs/nx-user.toml`, then `cargo nextest run -R latest`; the log read with `zstd -dc run.log.zst` |
| G0–G7 | `nix-shell -p go --run "bash $S/go.sh"`, then `go2.sh`, with `HOME`, `GOCACHE`, `GOPATH` under `$S/go`, `GOTOOLCHAIN=local`, `GOFLAGS=-count=1`; `TestX` has the subtests `"a b","a·b","x/y","f(1)","p\|q","tab\there","dup","dup","a::b"`, `TestY` has `"c\x01d"` and `"e<U+200B>f"`; go3 ran `go test ./np -count=1 -v -run 'TestY/e​f'` with the printed text, checked with `od -c` |
| J1–J7 | in `$S/js`: `npm install --no-save jest@30.5.2`, then `nix-shell -p nodejs --run "bash $S/js.sh"` with `CI=true`: `jest --cacheDirectory $S/js/cache --rootDir $S/js/t`, then `-t <pattern>`, then `--onlyFailures` |
| L | `gh api repos/O/R/releases/latest --jq '.tag_name+" "+.published_at'`; `git ls-remote --tags --refs https://github.com/python/cpython` |

## Appendix B. Versions

| tool | source read | version measured |
|---|---|---|
| purba | `a76e5924` | wheel of `9035a919`, CPython 3.12.14 |
| CPython | v3.12.14, v3.13.13, v3.14.4 | 3.12.14, 3.13.13, 3.14.4 (GIL), 3.14.7 (free-threaded, `t`) |
| ruff_python_parser | 0.0.23, from the cargo registry | — (read only; purba's wheel uses it) |
| Rust `char` | rust 1.100.1 | rustc 1.102.0-nightly (137d1d494 2026-11-22) |
| pytest | 9.2.0 (`2cd99b73`) | 9.2.0, CPython 3.12.14 |
| `cargo test` / libtest | rust 1.100.1; the reference at `b122dbbf` | cargo and rustc 1.95.0 |
| cargo-nextest | cargo-nextest-0.9.152 | 0.9.136 |
| `go test` | go1.27.4 | go1.26.10 linux/amd64 |
| Jest | v30.5.2 | 30.5.2, node v24.22.3 |

## Appendix C. Liveness

| project | latest release or tag | date |
|---|---|---|
| pytest-dev/pytest | release 9.2.0 | 2026-10-27 |
| python/cpython | tags v3.12.16, v3.13.18, v3.14.10 (no GitHub releases) | — |
| rust-lang/rust | release 1.100.1 | 2026-11-27 |
| rust-lang/reference | no releases; `master` at `b122dbbf`, 2026-11-25 | — |
| nextest-rs/nextest | release cargo-nextest-0.9.152 | 2026-11-13 |
| golang/go | tag go1.27.4 (no GitHub releases) | 2026-11-10 (tag commit) |
| jestjs/jest | release v30.5.2 | 2026-09-18 |
