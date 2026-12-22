## Spec, read against `main` at `f126b8e2`

### The answer

**Make L41 link the two records that name the strict checks of selection that the record of a test that returns nothing leaves out.**

```diff
-[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) names each strict check that selection runs.
+[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome), [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) and [a case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) name each strict check that selection runs.
```

The first and the third sentence of L41 do not change.

| # | claim | evidence |
|---|---|---|
| A1 | Selection runs 14 strict checks. | 11 by `Seen::Selection`: [`purba_comment.rs` L46-L56](https://github.com/kalonji-tools/purba/blob/f126b8e2/crates/selection/src/purba_comment.rs#L46-L56). `default-with-cases` and `same-inputs`: [the record of a test with cases, L40-L41](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md?plain=1#L40-L41). `case-of-another-module`: [the record that a case sits in the module of its test, L33](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L33). |
| A2 | Execution or fixtures sees each of the other 15 names of the tiers. | [the tiers, L54-L56](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54-L56) hold 29 names. `Seen::Run`: [`purba_comment.rs` L68-L76](https://github.com/kalonji-tools/purba/blob/f126b8e2/crates/selection/src/purba_comment.rs#L68-L76). `stock-parameter-set`: [the record of a case, L71](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L71). Five more: [the record of a stock, L119-L123](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119-L123). |
| A3 | The Decision Outcome of the three linked records names each of the 14, by its name or by its breach. | the probe below |
| A4 | The record of a case names `same-inputs` and `case-of-another-module`, and gives each the part selection. | [its table, L69 and L73](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L69-L73) |

<details><summary>The probe of A3: which Decision Outcome names each check, by name or by breach, at <code>f126b8e2</code></summary>

```bash
M=f126b8e2
D=docs/decisions
recs=(
  "returns-nothing:$D/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md"
  "decorators:$D/a-test-carries-only-purbas-own-decorators.md"
  "case:$D/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md"
)
checks=(
  'foreign-decorator|foreign-decorator'
  'foreign-framework|an import of pytest'
  'name-bound-again|name-bound-again'
  'not-one-comparison|not-one-comparison'
  'computed-expected|computed-expected'
  'patched-name|a \[patch\]'
  'mock-without-spec|a mock with no spec'
  'type-alone|only passes'
  'def-under-block|under a statement'
  'name-without-def|with no `def`'
  'returned-value|a `return` of a value'
  'default-with-cases|a default of a test with cases'
  'same-inputs|same-inputs'
  'case-of-another-module|case-of-another-module'
)
for c in "${checks[@]}"; do
  name=${c%%|*}; pat=${c#*|}
  hits=""
  for r in "${recs[@]}"; do
    label=${r%%:*}; path=${r#*:}
    n=$(git show "${M}:${path}" | sed -n '/^## Decision Outcome/,/^## Confirmation/p' | grep -c -E -- "$pat")
    [ "$n" -gt 0 ] && hits="$hits $label($n)"
  done
  printf '%-24s %s\n' "$name" "${hits:- NONE}"
done
```

```text
foreign-decorator         returns-nothing(1) decorators(2)
foreign-framework         returns-nothing(1)
name-bound-again          decorators(2)
not-one-comparison        returns-nothing(2)
computed-expected         returns-nothing(2)
patched-name              returns-nothing(1)
mock-without-spec         returns-nothing(1)
type-alone                returns-nothing(1)
def-under-block           decorators(3)
name-without-def          decorators(2)
returned-value            returns-nothing(3)
default-with-cases        returns-nothing(1)
same-inputs               case(1)
case-of-another-module    case(1)
```

</details>

### Disclosures

- **The issue is narrower.** It offered two fixes: link a record, or name the checks in the record that L41 links. A4 shows that a linked record can name two of the five checks. The body now names one file, and its Done when names the records that L41 links.
- **The table of the record of a test that returns nothing gets no row.** A row would restate a breach that another record decides: [the record of a test's decorators, L42-L48](https://github.com/kalonji-tools/purba/blob/f126b8e2/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L42-L48), and the table of A4.
- **The three links can go stale again.** A new record that adds a check that selection runs must add its link to L41. No gate checks that. [Write the record that a case sits in the module of its test](https://github.com/kalonji-tools/purba/pull/1478) added such a check, and L41 did not change. This is a judgement.
- **L41 is a Decision Outcome line, so its new words are the person's.** The diff above is a draft.
- **No probe of purba runs.** The change makes one record agree with three others, and no behaviour of purba changes.
- **One pull request, one file, one changed sentence.** No runner executes a record, so the plan comes when the draft opens, and says so.

Assisted-by: Claude:claude-opus-5-5

---

**Rows A1 and A2, and disclosures 1, 3, 4 and 6, hold breaches B2 to B7 of [post pass 1](https://github.com/kalonji-tools/purba/pull/1485#user-content-pass-1-breaches), which gives the fix of each.**
