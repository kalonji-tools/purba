## Corrections from the post pass of `e62132e4`

The spec has a type, so this comment corrects its lines, and a pointer marks each. It also corrects two comments above. The claims judge of the post pass of `e62132e4` on [the pull request](https://github.com/kalonji-tools/purba/pull/1081) found each one.

**The spec:**

1. **The twin of `name-without-def`.** The spec says that a suppression above the binding prints `line 5 suppresses above no test`, "and not the fault of the check". The probe prints the check's line, `[name-without-def] line 6 binds …`. What it leaves out is the fault of the suppression. Read: "and not the fault of its suppression".

   > [The corrections from the post pass of `3c2c528f`](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962940418), item 2, links the probe here.
2. **The case of `hook-replaced`.** The spec says that a test that replaces the hook in its own body is refused as `patched-name` first. The probe replaced `threading.excepthook`, and the case replaces `sys.unraisablehook`. For `sys.unraisablehook` in the body, the claim is unmeasured.

   > [The corrections from the post pass of `3c2c528f`](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962940418), item 2, links the case here.
3. **The twin of `foreign-framework`.** "Without it, the module does not load" is unmeasured: no posted run went without `PYTHONPATH=.`. [`tests/framework.bats` L8-L9](https://github.com/kalonji-tools/purba/blob/fb2dbee2/tests/framework.bats?plain=1#L8-L9) gives the reason for the stand-in.
4. **"No gate ties a check to a case"** is unmeasured. No posted probe shows it.
5. **"As `tests/kinds.bats` does".** [`tests/kinds.bats` L4-L5](https://github.com/kalonji-tools/purba/blob/fb2dbee2/tests/kinds.bats?plain=1#L4-L5) matches the exit code and the whole stdout, and the whole stderr of each case but the panic. It does not ask for an empty stderr. The comparison holds for the exit code and the stdout.

   > [The corrections from the post pass of `3c2c528f`](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962940418), item 1, withdraws this item: `tests/kinds.bats` asks for an empty stderr in 10 of its 12 tests, and the line of the spec stands.
6. **Two facts with no link.** The case of the warning of `-O` runs purba with `PYTHONOPTIMIZE=1`, at [`tests/optimize.bats` L17](https://github.com/kalonji-tools/purba/blob/fb2dbee2/tests/optimize.bats?plain=1#L17). `tests/strict.bats` holds the rules of the experiment shape, at [L4](https://github.com/kalonji-tools/purba/blob/fb2dbee2/tests/strict.bats?plain=1#L4).

**[The probe](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6961283743):**

7. **"The files of `tests/` that send each check".** The command it shows holds a placeholder, and does not print the table. The command below prints it, the same table. Its matcher counts each file of `tests/*.bats` with a line that names `[check]`, whether a case, a title or a comment holds it.

<details><summary><code>cover.sh</code>, and its output on <code>main</code> at <code>fb2dbee2</code></summary>

```bash
#!/usr/bin/env bash
# Prints each check, then each file of tests/ at $1 that holds a line naming [check].
head=$1
for n in foreign-decorator foreign-framework name-bound-again not-one-comparison \
  computed-expected second-path assert-before-expectation swallowed-raise patched-name \
  mock-without-spec iterator-read type-alone no-expectation readings-differ \
  assert-in-reading hook-replaced no-item def-under-block name-without-def returned-value; do
  printf '%-26s %s\n' "$n" "$(git grep -l -F "[$n]" "$head" -- 'tests/*.bats' | sed "s#^$head:tests/##" | tr '\n' ' ')"
done
```

```text
$ bash cover.sh fb2dbee2
foreign-decorator          
foreign-framework          framework.bats 
name-bound-again           twice.bats 
not-one-comparison         iterable.bats skeleton.bats strict.bats suppress.bats 
computed-expected          skeleton.bats strict.bats suppress.bats 
second-path                rules.bats 
assert-before-expectation  kinds.bats optimize.bats rules.bats skeleton.bats strict.bats suppress.bats 
swallowed-raise            rules.bats 
patched-name               fault.bats interrupt.bats kinds.bats patch.bats rules.bats 
mock-without-spec          interrupt.bats patch.bats 
iterator-read              iterable.bats 
type-alone                 expect_raise.bats 
no-expectation             kinds.bats skeleton.bats 
readings-differ            kinds.bats rules.bats 
assert-in-reading          rules.bats 
hook-replaced              rules.bats strict.bats 
no-item                    iterable.bats 
def-under-block            skeleton.bats 
name-without-def           skeleton.bats 
returned-value             suppress.bats 
```

</details>

**[The replacement](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962046269):**

8. **`tests/twice.bats` joined** in [`932b706d`](https://github.com/kalonji-tools/purba/commit/932b706d).
9. **`lint:needs` refuses a need whose part is not in the order of design,** at [`scripts/check-needs.sh` L70-L72](https://github.com/kalonji-tools/purba/blob/b2e363ab/scripts/check-needs.sh?plain=1#L70-L72).

**A probe that the pull request cites:**

10. **No crate holds an assay.**

```text
$ git grep -n -i assay b2e363ab -- crates | wc -l
0
```

> [The corrections from the post pass of `3c2c528f`](https://github.com/kalonji-tools/purba/issues/1067#issuecomment-6962940418), item 3: the grep counts the word. Read: "No line of `crates/` names an assay."

Assisted-by: Claude:claude-opus-5-5

