# Parsing decodes a module by its declaration, with CPython's codecs

## Context and Problem Statement

A module can declare its encoding on its first or second line.
CPython decodes it in any text encoding that Python knows.
Parsing read UTF-8 alone, and refused each module that declares another encoding.

| fact | source |
|---|---|
| a comment on line 1 or 2 declares the encoding, and CPython decodes the module in it | [the language reference](https://docs.python.org/3.12/reference/lexical_analysis.html#encoding-declarations) |
| CPython gives a `SyntaxError` for an unknown name, for `rot13`, and for a byte that the codec refuses | [issuecomment-7061183650.md L42-L45](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/codec-probe/issuecomment-7061183650.md) |
| CPython's codecs agree with CPython on 10 of 11 modules on 3.12, and on 11 of 11 on 3.14 | [issuecomment-7060907518.md L7, L24-L25](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md) |
| Rust's own decoders of `latin-1` and `ascii` agree with CPython on 8 of 11 modules on 3.12, and on 9 of 11 on 3.14, and refuse `cp1252` and `euc_jp` | [issuecomment-7060907518.md L9, L14-L15, L24-L25](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md) |
| `encoding_rs` knows no label `latin-1` or `euc_jp`, and reads `iso-8859-1` as windows-1252 | [issuecomment-7060907518.md L1, L28](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md) |
| `importlib.util.decode_source` says `encoding problem: utf-8` for a byte order mark before a declaration of `latin-1`, where CPython names `iso-8859-1` | [issuecomment-7060907518.md L1, L5, L29](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md) |
| 3.12 and 3.13 run a module whose comment holds a byte that is not UTF-8, and 3.14 refuses it | [issuecomment-7060907518.md L9, L21](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md) |

## Considered Options

- **`importlib.util.decode_source` on the bytes.** It gives the results of the codecs. For a byte order mark before another declaration, it gives the wrong words.
- **Rust decodes `latin-1` and `ascii` itself.** It refuses `cp1252` and `euc_jp`, which CPython runs. It copies a list of names that CPython keeps.
- **`encoding_rs`.** It refuses the label `latin-1`. It passes a module that CPython refuses.
- **UTF-8 alone.** A module that declares another encoding cannot run.
- **A module that its encoding cannot decode is an invocation error.** The tester fixes it in the module, and not in the command.
- **Command hands parsing a decoder from execution.** Parsing then holds no Python, and execution, which does not decode, crosses for it.
- **The codec decodes every module, a UTF-8 module too.** Each module then costs a call into Python.

## Decision Outcome

**Reach:** `crates/parsing/**` `crates/command/**`

**Area:** parsing

**Parsing decodes a module by its declaration, with CPython's codecs.**
Rust reads the declaration.
Where it names an encoding other than UTF-8, parsing hands the bytes to the text codec of that name.

- **Rust decodes a module with no declaration, or one that declares UTF-8.** [Parsing refuses a byte that is not UTF-8 in a comment, as CPython 3.14.1 does](parsing-refuses-a-byte-that-is-not-utf-8-in-a-comment.md#decision-outcome) hands the codec a module that declares an alias of UTF-8, such as `utf8`, when Rust cannot decode it.
- **A module that its encoding cannot decode is a project error.** CPython gives it a `SyntaxError`.

| a module that its encoding cannot decode | an example |
|---|---|
| it names no codec | `# coding: foobar` |
| it names a codec that is not a text encoding | `# coding: rot13` |
| the codec refuses a byte | `0x81` under `# coding: cp1252` |
| a byte order mark comes before a declaration other than UTF-8 | a byte order mark, then `# coding: latin-1` |
| it declares no encoding, and a byte is not UTF-8 | `0xff` |

**Downside:**

- **Parsing crosses the seam.** [purba crosses the seam in execution, assertion, parsing, fixtures and kit](the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) names what crosses.
- **The design of the seam can change how parsing calls a codec.** Parsing's design ends before the design of the seam. That order is an exception to [a design in depth waits for what it assumes](a-design-in-depth-waits-for-what-it-assumes.md#decision-outcome), where a design waits for each concern that crosses it.
- **The line of the project error names the encoding as the module declares it.** For a byte order mark before a declaration of `latin-1`, purba says `latin-1 with BOM`, and CPython says `iso-8859-1 with BOM`.

## Confirmation

`mise run test:rust` checks the text of a module for each of `latin-1`, `iso-8859-1`, `cp1252` and `euc_jp`.
It also checks the error of each module that its encoding cannot decode.
`mise run test:wheel` checks on each supported CPython that a module that declares `latin-1` runs its test.
It also checks that a byte order mark before a declaration of `latin-1`, and the unknown encoding `foobar`, each give a project error.

[How does each way of decoding a module look to the tester?](https://github.com/kalonji-tools/purba/issues/1137) holds the measurement, in [issuecomment-7060907518.md L5-L31](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/issuecomment-7060907518.md).

## Evidence

- **[codec-probe](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/codec-probe/).** The agent's probe on the pull request [feat: decode a module by its declaration with CPython's codecs](https://github.com/kalonji-tools/purba/pull/1139), as it read on 2026-11-21. It imports each module of `parse.rs` that declares an encoding, or holds a byte that is not UTF-8. It runs on CPython 3.12.15, 3.13.13, 3.14.4 and `3.14.10t`, and prints the value or the `SyntaxError` of each module.
- **[decoding-look-prototype](../evidence/parsing-decodes-a-module-by-its-declaration-with-cpythons-codecs/decoding-look-prototype/).** The agent's resolution of [How does each way of decoding a module look to the tester?](https://github.com/kalonji-tools/purba/issues/1137), as it read on 2026-11-21. Its prototype runs 11 modules with each of five ways to decode, on CPython 3.12.14, 3.13.13, 3.14.4 and `3.14.10t`. It counts the modules on which each way agrees with CPython.
