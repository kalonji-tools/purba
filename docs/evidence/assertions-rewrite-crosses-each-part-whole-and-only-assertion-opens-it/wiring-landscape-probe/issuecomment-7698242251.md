## Probe: what `lint:wiring` reads of the Rust source, at `c49527f8`

The only Rust file that `check-wiring.sh` names is `crates/errors/src/panic.rs`, and its read of that file takes only each text in double quotes from the line that starts `const PARTS: ` to the first `];`. So the script reads no `use` in the Rust source. The matcher is the grep for `.rs`.

```text
$ git grep -n -e '\.rs' c49527f8 -- scripts/check-wiring.sh
c49527f8:scripts/check-wiring.sh:8:# Each part that the landscape names and PARTS in crates/errors/src/panic.rs does
c49527f8:scripts/check-wiring.sh:41:held_in=crates/errors/src/panic.rs
$ git show c49527f8:scripts/check-wiring.sh | sed -n '41,56p'
held_in=crates/errors/src/panic.rs
[[ -r "${held_in}" ]] ||
  cannot "${held_in} cannot be read."
held=$(awk '
  /^const PARTS: / { found = 1; inside = 1 }
  inside {
    rest = $0
    while (match(rest, /"[^"]*"/)) {
      print substr(rest, RSTART + 1, RLENGTH - 2)
      rest = substr(rest, RSTART + RLENGTH)
    }
  }
  inside && /\];/ { exit }
  END { exit !found }
' "${held_in}") ||
  cannot "${held_in} has no list named PARTS."
```
