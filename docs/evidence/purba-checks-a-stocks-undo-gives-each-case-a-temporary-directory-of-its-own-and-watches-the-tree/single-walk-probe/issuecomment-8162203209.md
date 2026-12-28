## Probe: what the prototype's own walks see

On the wheel of [`cb90301e`](https://github.com/kalonji-tools/purba/blob/cb90301e/crates/execution/src/hand.rs#L203-L205), with CPython 3.13.13, on Linux, at N=1. `case` walks after each case. `module` walks only before and after the cases of the module.

`module` sees a file that one test makes. It sees no change where a later test removes that file, and `case` names both tests.

[The answers](https://github.com/kalonji-tools/purba/issues/1860#issuecomment-8161783424) took the second row of that comparison from two lists of the folder around a run with no walk. This probe uses the walk of the wheel.

<details><summary><code>once.sh</code></summary>

```bash
#!/usr/bin/env bash
# once.sh PURBA: N=1. What the prototype's own walks print: a walk after each case (`case`),
# and a walk only before and after the cases of the module (`module`).
set -u
B=$1
quiet='pass' make='pathlib.Path("f").write_text("x")' remove='pathlib.Path("f").unlink()'
probe() { # name, three acts
  local name=$1 walk i act; shift
  for walk in case module; do
    local d; d=$(mktemp -d); cd "$d" || exit 1
    printf '[tool.purba]\n' > pyproject.toml
    { printf 'import pathlib\n'; i=0; for act in "$@"; do i=$((i + 1)); printf '\n\ndef test_%s():\n    %s\n    got = 1\n    assert got == 1\n' "$i" "$act"; done; } > test_a.py
    echo "$name, walk=$walk"
    PURBA_PROTO_CASES=1 PURBA_PROTO_WALK=$walk PURBA_PROTO_TIMES=$d.tsv "$B" test_a.py 2>&1 | grep -E 'PROTOTYPE walk|between the walks|cases:' | sed 's/^ */   /'
    cd / && rm -r "$d" "$d.tsv"
  done
}
probe "test_2 makes f" "$quiet" "$make" "$quiet"
probe "test_1 makes f, test_3 removes it" "$make" "$quiet" "$remove"
```

</details>

<details open><summary>Its output</summary>

```text
2026-12-28T19:44:42Z
test_2 makes f, walk=case
   purba: PROTOTYPE walk: ./f changed
   (between the walks: test_2)
   3 cases: 3 passed
test_2 makes f, walk=module
   purba: PROTOTYPE walk: ./f changed
   (between the walks: test_1, test_2, test_3)
   3 cases: 3 passed
test_1 makes f, test_3 removes it, walk=case
   purba: PROTOTYPE walk: ./f changed
   (between the walks: test_1)
   purba: PROTOTYPE walk: ./f changed
   (between the walks: test_3)
   3 cases: 3 passed
test_1 makes f, test_3 removes it, walk=module
   3 cases: 3 passed
```

</details>

Assisted-by: Claude:claude-opus-5-6
