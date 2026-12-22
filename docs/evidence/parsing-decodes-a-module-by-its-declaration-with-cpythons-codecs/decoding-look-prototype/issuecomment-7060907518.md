## Resolved

The prototype is on [`proto/1137-decoding` at `36e9a72b`](https://github.com/kalonji-tools/purba/tree/36e9a72b3b26291a346afd43b1120f9dc9e7c2a8/crates/parsing/proto-1137-decoding), which is never merged. It was built from `main` at `98de3a97`. Its README has the commands, and [`results.tsv`](https://github.com/kalonji-tools/purba/blob/36e9a72b3b26291a346afd43b1120f9dc9e7c2a8/crates/parsing/proto-1137-decoding/results.tsv) holds every line of the run.

**The ways.** `PURBA_DECODER` picks one of five ways. The four of the question are `utf8`, `latin1-ascii`, `encoding_rs` and `cpython-codecs`, where Rust reads the declaration and CPython's codec of that name decodes. The fifth, `cpython`, hands the bytes to `importlib.util.decode_source`. `PURBA_REFUSAL` picks the line of a module that the way cannot decode: an invocation error, exit 3, or a project error, exit 4.

**The run.** 11 modules, with each way, on 3.12.14, 3.13.13, 3.14.4 and 3.14.10t. purba gives each module the same result on all four. CPython's own result is a real import, then a call of `test_one`.

| module | CPython | `utf8` | `latin1-ascii` | `encoding_rs` | `cpython-codecs` | `cpython` |
|---|---|---|---|---|---|---|
| `latin-1`, then `é` | passed | exit 3 | passed | exit 3: no label `latin-1` | passed | passed |
| `latin-1`, then the byte `0x80` | passed | exit 3 | passed | exit 3: no label `latin-1` | passed | passed |
| `iso-8859-1`, then the byte `0x80` | passed | exit 3 | passed | **failed**: read as `€` | passed | passed |
| `cp1252`, then `€` | passed | exit 3 | exit 3 | passed | passed | passed |
| `euc_jp`, then `日本` | passed | exit 3 | exit 3 | exit 3: no label `euc_jp` | passed | passed |
| `latin-1`, then ASCII only | passed | exit 3 | passed | exit 3: no label `latin-1` | passed | passed |
| `latin-1` with `\r\n` line ends | passed | exit 3 | passed | exit 3: no label `latin-1` | passed | passed |
| `ascii`, then the byte `0xe9` | `SyntaxError` | exit 3 | exit 3 | **passed** | exit 3 | exit 3 |
| a byte order mark, then `latin-1` | `SyntaxError` | exit 3 | exit 3 | exit 3 | exit 3 | exit 3 |
| a byte that is not UTF-8, in code | `SyntaxError` | exit 3 | exit 3 | exit 3 | exit 3 | exit 3 |
| a byte that is not UTF-8, in a comment | passed on 3.12 and 3.13, `SyntaxError` on 3.14 | exit 3 | exit 3 | exit 3 | exit 3 | exit 3 |

A way agrees with CPython when it passes what CPython runs and refuses what CPython refuses.
On 3.12, `utf8` agrees on 3 of 11, `latin1-ascii` on 8, `encoding_rs` on 3, and `cpython-codecs` and `cpython` on 10.
On 3.14, each agrees on one more: the byte in a comment.

**What the run shows.**
- `encoding_rs` knows no label `latin-1` or `euc_jp`, so row 2 of the map's destination fails with it. It reads `iso-8859-1` as windows-1252, and it passes a module that CPython refuses.
- `cpython-codecs` and `cpython` give each module the same outcome. Their words differ: for a byte order mark, then `latin-1`, `cpython` says `encoding problem: utf-8`, and CPython says `encoding problem: iso-8859-1 with BOM`.
- No way passes the byte in a comment as 3.12 and 3.13 do. Their compiler does not check the bytes of a comment, and no way to decode can copy that.
- `\r\n` line ends give the same outcome with each way that decodes `latin-1`.

**The two lines of a refusal**, with `cpython-codecs`:

```
$ PURBA_REFUSAL=project purba test_bom_latin1.py
test_bom_latin1.py project error: SyntaxError: encoding problem: latin-1 with BOM
0 cases; 1 project error
exit=4
$ PURBA_REFUSAL=invocation purba test_bom_latin1.py
purba: invocation error: cannot read test_bom_latin1.py: encoding problem: latin-1 with BOM
exit=3
```

**Costs that the prototype shows.**
- `cpython-codecs` and `cpython` call Python from parsing, and [the record of the seam](https://github.com/kalonji-tools/purba/blob/98de3a97/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) says that nothing crosses into parsing.
- `encoding_rs` is a new crate, and `latin1-ascii` holds a list of names that CPython keeps for itself.

The grilling issue [Does parsing decode a module by its encoding declaration, as CPython does?](https://github.com/kalonji-tools/purba/issues/644) decides with this evidence.

Assisted-by: Claude:claude-opus-5-5
