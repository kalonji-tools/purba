## One more post pass, reached through a link to a whole pull request

The study above reads only the links to a comment. So it misses a post pass that a record reaches through a link to a whole pull request.

| record:line | copy task | what the line takes from the post pass | another source that decides it |
|---|---|---|---|
| `a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md` L13 | 4 | CPython 3.12.14 warns for `assert (1,) * 2` and not for `assert _purba_ran(0, (1,) * 2)`, and CPython 3.14.7 warns for neither | the command below, on those two versions of CPython |

The row cites "the post pass of [the pull request of the issue](https://github.com/kalonji-tools/purba/pull/875)". Row R25 of [the findings of the research](https://github.com/kalonji-tools/purba/issues/1695#issuecomment-7921331868) puts its fact on L11 of comment 6742101857, whose heading is `## Post pass`.
With this row, the table holds 5 post passes and 6 record lines.

The research put the facts of 32 links to a whole issue in a comment. 2 of those 32 comments are post passes: 6742101857, and 7783395371. The table above already holds 7783395371, because L20 of `a-test-that-a-finding-asks-for-may-pass-before-the-code.md` also links it.

On 2026-12-22 the person agreed that [the copy task for batch 4](https://github.com/kalonji-tools/purba/issues/1709) shows this command in row L13, and copies no post pass. So that copy task does not wait for this issue.

<details><summary>The command and its output</summary>

```bash
#!/usr/bin/env bash
# Row L13 of a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md: which CPython warns for which assert.
# Usage: bash l13.sh <python> [<python> ...]
set -uo pipefail
for py in "$@"; do
  "$py" -I -c 'import sys, sysconfig; print("CPython", sys.version.split()[0], "abiflags", repr(sysconfig.get_config_var("ABIFLAGS")))'
  for src in 'assert (1,) * 2' 'assert _purba_ran(0, (1,) * 2)'; do
    out=$("$py" -I -W always -c "compile('''$src''', 't.py', 'exec')" 2>&1)
    echo "  $src -> ${out:-no warning}"
  done
done
```

Run on 2026-12-22 with three builds of CPython. The build of 3.14.7 is free-threaded, so a build of 3.14.4 with the GIL also ran.

```text
CPython 3.12.14 abiflags ''
  assert (1,) * 2 -> t.py:1: SyntaxWarning: assertion is always true, perhaps remove parentheses?
  assert _purba_ran(0, (1,) * 2) -> no warning
CPython 3.14.7 abiflags 't'
  assert (1,) * 2 -> no warning
  assert _purba_ran(0, (1,) * 2) -> no warning
CPython 3.14.4 abiflags ''
  assert (1,) * 2 -> no warning
  assert _purba_ran(0, (1,) * 2) -> no warning
```

The 32 comments come from the column "place" of the spans of the research for the links to a whole issue. The first heading of each was read. 2 name a post pass.

</details>

Assisted-by: Claude:claude-opus-5-5
