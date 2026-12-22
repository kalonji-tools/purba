## Probe: the facts of the record, at `95da20f6`

Each row of the facts table of "A change to the landscape starts no job of the build" that states a count of commits, runs, jobs, minutes or lines, or a "not", links this probe. The row of the matrix of the build links the lines of `ci.yml` that list each job. It runs the commands of [the probe on #1452](https://github.com/kalonji-tools/purba/issues/1452#issuecomment-7696081664), which gave its method in words only, and names the matcher of each count. Ran at the head `5c1ea878` of this branch, on the commits up to `95da20f6`.

<details><summary>The script</summary>

```bash
set -euo pipefail
M=95da20f6
R=kalonji-tools/purba
. scripts/report.sh
. scripts/attributes.sh

echo "--- fact 1: what under the build names LANDSCAPE.md at ${M}"
git grep -n 'LANDSCAPE' "${M}" -- crates tests Cargo.toml pyproject.toml .cargo | cut -c1-110
echo "--- fact 1: the lines of ci.yml that name LANDSCAPE, at ${M}"
git show "${M}:.github/workflows/ci.yml" | grep -c 'LANDSCAPE' || echo "grep exit $?"

echo "--- fact 4: check-wiring.sh at ${M} names neither PARTS nor panic.rs"
git grep -c -e 'PARTS' -e 'panic\.rs' "${M}" -- scripts/check-wiring.sh || echo "grep exit $?"

echo "--- fact 5: the lines of paths in .config/gates at ${M}"
git show "${M}:.config/gates" | grep -c -v -e '^#' -e '^$'

echo "--- facts 2 and 3: each commit from 7eff5bee to ${M} that changes LANDSCAPE.md"
parts() {
  git show "$1:LANDSCAPE.md" 2>/dev/null |
    awk '$0=="## The parts and their dependencies"{s=1;next} /^## /{s=0} s && /^- \*\*/{sub(/^- \*\*/,""); sub(/\.\*\*.*/,""); print}' |
    sort
}
printf 'commit\tbuild\talone\tparts\tcrates\n'
for c in $(git rev-list --reverse --first-parent "7eff5bee^..${M}" -- LANDSCAPE.md); do
  p=$c^
  scratch=$(mktemp -d)
  # build: does the change start the build, by the marks of the parent.
  build=$(.github/scripts/changed.sh build "$p" "$c" 2>/dev/null | cut -d= -f2)
  git show "$p:.config/gates" >"$scratch/gates"
  git diff -z --name-only --no-renames "$p" "$c" | tr '\0' '\n' | grep -vx 'LANDSCAPE.md' |
    tr '\n' '\0' >"$scratch/files" || true
  # alone: no path but LANDSCAPE.md carries the mark build.
  other=no
  if [[ -s "$scratch/files" ]]; then
    while IFS= read -r -d '' _path && IFS= read -r -d '' _ && IFS= read -r -d '' state; do
      [[ "$state" == unset ]] || { other=yes; break; }
    done < <(attr_states "$scratch" "$scratch/gates" build <"$scratch/files" 2>/dev/null) || other=unknown
  fi
  alone=no; [[ "$build" == true && "$other" == no ]] && alone=yes
  changed=no; [[ "$(parts "$p")" == "$(parts "$c")" ]] || changed=yes
  crates=$(git diff --name-only "$p" "$c" -- crates | wc -l)
  printf '%s\t%s\t%s\t%s\t%s\n' "${c:0:8}" "$build" "$alone" "$changed" "$crates"
  rm -rf "$scratch"
done

echo '--- fact 2: the runs of CI on the pull request of each commit where LANDSCAPE.md alone starts the build'
echo '(a job counts when its name starts rust or wheel and it did not skip; the latest attempt of each run; a minute is completed_at - started_at, summed, then floored)'
printf 'commit\tpr\truns\tjobs\tminutes\n'
for c in 191493ef a8e13661 b9d46b3a a28f2741 61b2e5e8; do
  pr=$(gh api "repos/$R/commits/$c/pulls" --jq '.[0].number')
  head=$(gh pr view "$pr" -R "$R" --json headRefName --jq .headRefName)
  runs=0 jobs=0 secs=0
  for id in $(gh run list -R "$R" --workflow CI --branch "$head" --limit 50 --json databaseId --jq '.[].databaseId'); do
    out=$(gh api "repos/$R/actions/runs/$id/jobs?filter=latest&per_page=100" --jq '
      [.jobs[] | select((.name|test("^(rust|wheel)")) and .conclusion != "skipped" and .started_at != null and .completed_at != null)
       | ((.completed_at|fromdate) - (.started_at|fromdate))] | "\(length) \(add // 0)"')
    n=${out% *} s=${out#* }
    ((n > 0)) && runs=$((runs + 1))
    jobs=$((jobs + n)) secs=$((secs + s))
  done
  printf '%s\t#%s\t%s\t%s\t%s\n' "$c" "$pr" "$runs" "$jobs" "$((secs / 60))"
done
```

</details>

```text
--- fact 1: what under the build names LANDSCAPE.md at 95da20f6
95da20f6:crates/errors/src/panic.rs:100:/// The parts, as "The parts and their dependencies" in `LANDSCAPE.md`
95da20f6:crates/errors/src/panic.rs:168:        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../LANDSCA
--- fact 1: the lines of ci.yml that name LANDSCAPE, at 95da20f6
0
grep exit 1
--- fact 4: check-wiring.sh at 95da20f6 names neither PARTS nor panic.rs
grep exit 1
--- fact 5: the lines of paths in .config/gates at 95da20f6
41
--- facts 2 and 3: each commit from 7eff5bee to 95da20f6 that changes LANDSCAPE.md
commit	build	alone	parts	crates
aa63100b	true	no	yes	10
6740a694	true	no	no	9
7c940b24	true	no	no	13
a76e5924	true	no	no	6
191493ef	true	yes	no	0
e805ff4f	true	no	yes	3
1ca7b00e	true	no	no	15
c3124a62	true	no	no	5
a8e13661	true	yes	no	0
b9d46b3a	true	yes	no	0
a28f2741	true	yes	no	0
61b2e5e8	true	yes	no	0
--- fact 2: the runs of CI on the pull request of each commit where LANDSCAPE.md alone starts the build
(a job counts when its name starts rust or wheel and it did not skip; the latest attempt of each run; a minute is completed_at - started_at, summed, then floored)
commit	pr	runs	jobs	minutes
191493ef	#1335	4	32	113
a8e13661	#1449	4	32	121
b9d46b3a	#1473	4	32	76
a28f2741	#1497	4	32	98
61b2e5e8	#1496	7	50	155
```

In facts 2 and 3, `alone` is `yes` for 5 of the 12 commits, `parts` is `yes` for 2, and each of those 2 changes paths under `crates/`. The 5 pull requests sum to 23 runs, 178 jobs and 563 minutes.
