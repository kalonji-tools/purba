## The probe, 4: the jobs that failed in each run of a 429

On the first attempt of each run in [the probe, 2](https://github.com/kalonji-tools/purba/issues/1615#issuecomment-7893623588): the jobs that failed, each link that `lint:links` refused, and each lint task that failed.

<details><summary>The script</summary>

```bash
#!/usr/bin/env bash
# For each run of CI that met a 429: the jobs that failed, each link that the
# link gate refused, and each lint task that failed, on its first attempt.
# gh writes each colour code of the log as the text `^[[...m`, so it goes first.
for run in 50033805608 50180924810 50276049242 50340539688; do
  echo "== ${run}"
  gh api "repos/kalonji-tools/purba/actions/runs/${run}/attempts/1/jobs?per_page=100" \
    --jq '[.jobs[] | select(.conclusion=="failure") | .name] | "failed jobs: " + join(", ")'
  log=$(gh run view "${run}" --repo kalonji-tools/purba --attempt 1 --log-failed |
    sed 's/\^\[\[[0-9;]*m//g')
  # The refusal is one `::error::` line, and `%0A` joins its entries.
  grep '\[lint:links\] ::error::' <<<"${log}" |
    grep -o '\[[0-9A-Z]*\] https[^ %]*' | sed 's/^/refused: /' | sort -u
  grep -o '\[lint:[a-z:-]*\] *ERROR task failed' <<<"${log}" | sort -u
done
```

</details>

```text
== 50033805608
failed jobs: Quality, CI
refused: [429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
[lint:links] ERROR task failed
== 50180924810
failed jobs: Quality, CI
refused: [429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
[lint:links] ERROR task failed
== 50276049242
failed jobs: Quality, rust ubuntu-latest, wheel ubuntu-latest py3.14t, wheel ubuntu-latest py3.13, wheel ubuntu-latest py3.14, wheel macos-latest py3.12+3.14t, wheel macos-latest py3.13+3.14, wheel ubuntu-latest py3.12, CI
refused: [429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
[lint:rust] ERROR task failed
== 50340539688
failed jobs: Quality, CI
refused: [429] https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test
refused: [429] https://docs.pytest.org/en/stable/explanation/anatomy.html
[lint:links] ERROR task failed
```

In runs 50033805608, 50180924810 and 50340539688, only `Quality` and `CI` failed, and `lint:links` refused only `[429]` lines.
In run 50276049242, `lint:rust`, the job `rust ubuntu-latest` and six `wheel` jobs failed too, so that run was red without the 429.

Assisted-by: Claude:claude-opus-5-5
