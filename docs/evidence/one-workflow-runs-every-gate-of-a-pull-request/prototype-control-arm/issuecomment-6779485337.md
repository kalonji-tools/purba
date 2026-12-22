## Resolution

Today's CI runs in [`snregales-agent/purba-ci-proto`](https://github.com/snregales-agent/purba-ci-proto) as it runs in purba. Over the last 10 green runs of each gate that ran the tests, `Scripts` takes a median 647 s, and its Linux jobs alone take 266 s. So the bar of each arm is **326 s**. `Sign-off` keeps each of its four guarantees there: each probe gave the result it must give.

```
median span, last 10 green runs that ran the tests, s     ┆ = bar of each arm, 326 s     1 █ = 15 s

Scripts  ██████████████████████┆████████████████████    647  bats macOS 599 · Linux alone 266
Build    ██████████████████████┆█████████████           520  macOS wheel job waits 120
Quality  ██████████████████████┆█                       352  lint macOS 305
Commits  █                     ┆                          8
Records  █                     ┆                          8

purba, by the task that measured it:   Scripts 640 · Build 360 · Quality 368 · Linux-only Scripts 254
```

| Recorded | Value |
| --- | --- |
| `main` of the prototype | `9800248`: purba's `e9a398a` and one commit, the slug of the App from a variable |
| The stand-in App | slug `purba-ci-proto-sign`, App id 5698136, installed on the repository alone |
| The pull request | [snregales-agent/purba-ci-proto#2](https://github.com/snregales-agent/purba-ci-proto/pull/2), branch `control`: 15 timed pushes, then 3 pushes for the probes |
| The bar of each arm | 266 s + 60 s = **326 s** |

### 1. The spans

Each figure is the median of the last 10 green runs of the gate, from `span.sh` and `median.sh` of [the task that measured today's CI](https://github.com/kalonji-tools/purba/issues/920#issuecomment-6767750852). Each push changed a path that `.config/gates` marks for `build` and for `scripts`, so each run of `Scripts` and `Build` ran its tests.

| Gate | All jobs, p50 | p90 | Linux alone, p50 | The step that takes the time |
| --- | --: | --: | --: | --- |
| `Scripts` | 647 | 1254 | **266** | bats on macOS, 599 |
| `Build` | 520 | 802 | 119 | a macOS wheel job waits 120 for a runner |
| `Quality` | 352 | 682 | 85 | the lint on macOS, 305 |
| `Commits` | 8 | 9 | 8 | |
| `Records` | 8 | 9 | 8 | |

`Build` is 160 s slower than in purba. Its macOS wheel jobs waited a median 120 s for a runner, where purba's waited 89 s. GitHub reported short capacity for macOS arm64 runners that day (section 3). The bar reads Linux jobs alone, so the wait does not move it.

### 2. The probes of `Sign-off`

| Probe | What was done | Result |
| --- | --- | --- |
| P2 no approval | the 15 timed pushes, with no approval | each of the 45 `sign` jobs that their gates started minted the token of the App, logged `no approval stands on this head, so there is nothing to accept`, and posted no `Sign-off` |
| P3 a gate that is not green | a signed push; its `Scripts` run cancelled; then the person approved | [the `sign` job](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42890977069) logged `Scripts concluded cancelled` and `a gate is not green on this head, so there is nothing to accept yet`, and posted no `Sign-off` |
| Each guarantee met | the same head; `Scripts` run again, green | [`Sign-off` success](https://github.com/snregales-agent/purba-ci-proto/runs/130102133254), `Accepted by @snregales`; each of the 16 commits got `Accepted-by: snregales <31469087+snregales@users.noreply.github.com>`, and the App carried the 5 gate verdicts to the new head |
| P4 the branch edits `sign.yml` | a signed commit that set the `if:` of the `sign` job to `true` and added a step that prints a marker | [the branch's copy](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42894165124) started the `sign` job on `pull_request`, and GitHub refused it before its first step: `Branch "refs/pull/2/merge" is not allowed to deploy to sign due to environment protection rules`. [The `workflow_run` job](https://github.com/snregales-agent/purba-ci-proto/actions/runs/42894357249) ran the file of `main` at `9800248`, and its log holds no marker |
| P1 an unsigned commit | a commit with no `Signed-off-by:`; the gates green; the person approved | [`Sign-off` failure](https://github.com/snregales-agent/purba-ci-proto/runs/130132902638), `Refused before anything was rewritten`, naming `4c10673 chore: probe a commit with no sign-off (#2)`; the head stayed `4c10673` |

P3 used a cancelled run, not a failed one. `require_green` treats each conclusion other than `success` the same way. A failed gate needs a fix push, and a push dismisses the approval.

### 3. The red pushes

5 of the 15 pushes had a gate that was not green. None was a defect of the CI.

| Push | Gate | Cause |
| --- | --- | --- |
| 3 | `Build`, `Quality` | GitHub cancelled 2 macOS wheel jobs: `The job was not acquired by Runner of type hosted even after multiple attempts`. `lint:links` on macOS got a 503 from github.com |
| 4 | `Build`, `Quality` | a macOS job that no runner took; `lint:links` got a 503 on Linux and on macOS |
| 6 | `Quality` | `Quality-macOS`: no runner took it |
| 7, 8 | `Build` | macOS jobs that no runner took |

The 503 came from one link in `.config/tasks.toml`, `https://github.com/PyO3/maturin/blob/v1.15.0/src/cargo_options.rs#L261-L267`. `lint:links` reads each link of a file the branch changes, and the first 4 pushes changed that file. The same address answered 200 to three requests from outside GitHub Actions. So purba has the same exposure: a pull request that changes `.config/tasks.toml` can go red on a 503 from github.com.

### 4. Where the run left the steps of the ticket

- **The change to `main` is 5 lines in 2 files, not one line.** `check-run.sh` reads `SIGN_APP_SLUG`, and is `purba-sign` with none. `sign.yml` passes it from a variable of the repository. With the change, `mise run lint` passes, and the 58 bats tests of `check-run.bats`, `write-acceptance-trailer.bats` and `carry-verdicts.bats` pass.
- **A count of 10 is 10 green runs of each gate, not 10 pushes.** The person decided it on 2026-11-10, after 4 of 7 pushes were red. A push whose only failures are macOS jobs that no runner took, and the job `Build` that waits on them, does not stop the run. Two other red pushes in a row stop it. Push 15 was one more than needed, because the API counted 9 green runs of `Build` when 10 had finished. `N=10` reads the last 10.
- **From push 5, each push changed `.cargo/clippy.toml`, not `.config/tasks.toml`.** `.config/gates` marks both for `build` and `scripts`. `.cargo/clippy.toml` holds no github.com link, and no cache key hashes it.
- **The person approved twice.** The ruleset dismisses an approval on each push, so P3 and the success need one approval, and P1 needs another. P2 needs none, and P4 needs none.
- **The agent signed its own commits.** Each commit holds `Signed-off-by: snregales-agent`; the origin rule asks for an address in a trailer, not for a person.
- **`steps.sh` reads one branch.** `.github/dependabot.yml` came with the tree, and Dependabot opened a pull request on the day the repository was made, and it was closed. `steps.sh` reads `branch=control`, so no other run reaches the count.

### 5. How an arm runs, from this run

- **Its `main`** is `9800248` with the arm's change. The repository keeps the ruleset `protect-main` (a copy of purba's, with `Sign-off` from App 5698136), the environment `sign` (deploys from `main` alone, no admin bypass), `bump.yml` and `release.yml` disabled.
- **A new branch and pull request for each arm**, so `BRANCH=<the arm's branch>` keeps the runs of each arm apart.
- **The scripts** below. They need `gh`, `jq` and GNU `awk`.

<details><summary>The change to <code>steps.sh</code></summary>

```diff
-repo=repos/kalonji-tools/purba
+repo=repos/${REPO:-snregales-agent/purba-ci-proto}
...
-  gh api "$repo/actions/workflows/$wf/runs?per_page=${N:-30}&status=success&event=pull_request" \
+  gh api "$repo/actions/workflows/$wf/runs?per_page=${N:-30}&status=success&event=pull_request&branch=${BRANCH:-control}" \
```

Then `N=10 ./steps.sh >rows.tsv`, `./median.sh rows.tsv` and `./span.sh rows.tsv`, as the task that measured today's CI runs them. `median.sh` and `span.sh` are unchanged.

</details>

<details><summary><code>push-control3.sh</code>, the pushes</summary>

```bash
#!/usr/bin/env bash
# usage: AGENT_TOKEN=... ./push-control3.sh <first> <last>
# Pushes until Quality and Build each hold 10 green runs on the branch. A red push
# whose only failures are macOS jobs that no runner took, plus the job `Build`
# that waits on them, never stops the loop. Two other reds in a row stop it.
set -uo pipefail
R=snregales-agent/purba-ci-proto
BR=${BRANCH:-control}
LOG=${LOG:-push.log}
export GH_TOKEN=$AGENT_TOKEN
push() {
  git -c credential.helper= \
    -c 'credential.helper=!f(){ echo username=x-access-token; echo "password=$AGENT_TOKEN"; }; f' \
    push -q https://github.com/$R.git "$BR:refs/heads/$BR"
}
wait_gates() {
  local deadline=$((SECONDS + 2700)) runs n open
  while :; do
    sleep 30
    runs=$(gh api "repos/$R/actions/runs?head_sha=$1&event=pull_request&per_page=50" \
      --jq '[.workflow_runs[] | select(.name | test("^(Quality|Build|Scripts|Commits|Records)$"))]') || continue
    n=$(jq 'map(.name) | unique | length' <<<"$runs")
    open=$(jq 'map(select(.status != "completed")) | length' <<<"$runs")
    if [[ "$n" -eq 5 && "$open" -eq 0 ]]; then echo "$runs"; return 0; fi
    ((SECONDS < deadline)) || return 1
  done
}
capacity_only() {
  local id jid name concl msg
  for id in $(jq -r '.[] | select(.conclusion != "success") | .id' <<<"$1"); do
    while IFS=$'\t' read -r jid name concl; do
      [[ "$name" == "Build" ]] && continue
      [[ "$concl" == "cancelled" ]] || return 1
      msg=$(gh api "repos/$R/check-runs/$jid/annotations" --jq '.[].message') || return 1
      grep -q 'was not acquired by Runner' <<<"$msg" || return 1
    done < <(gh api "repos/$R/actions/runs/$id/jobs?per_page=100" \
      --jq '.jobs[] | select(.conclusion != "success" and .conclusion != "skipped") | [.id, .name, .conclusion] | @tsv')
  done
}
greens() {
  gh api "repos/$R/actions/workflows/$1/runs?branch=$BR&event=pull_request&status=success&per_page=100" \
    --jq '.total_count'
}
reds=0
for i in $(seq "$1" "$2"); do
  q=$(greens quality.yml) b=$(greens build.yml)
  if ((q >= 10 && b >= 10)); then echo "push $i: not needed, Quality $q and Build $b green" >>"$LOG"; break; fi
  sed -i -E '/^# control push [0-9]+$/d' .cargo/clippy.toml
  echo "# control push $i" >>.cargo/clippy.toml
  git add .cargo/clippy.toml
  git commit -q -m "chore: mark control push $i (#2)" -m "Signed-off-by: snregales-agent <327430342+snregales-agent@users.noreply.github.com>"
  sha=$(git rev-parse HEAD)
  push || { echo "push $i: git push failed" >>"$LOG"; exit 1; }
  echo "push $i: $sha pushed $(date -u +%FT%TZ)" >>"$LOG"
  runs=$(wait_gates "$sha") || { echo "push $i: timed out" >>"$LOG"; exit 1; }
  echo "push $i: $(jq -r 'map("\(.name)=\(.conclusion)") | sort | join(" ")' <<<"$runs")" >>"$LOG"
  if ! jq -e 'any(.conclusion != "success")' <<<"$runs" >/dev/null; then
    reds=0
  elif capacity_only "$runs"; then
    echo "push $i: a capacity red, no macOS runner took a job; pushing on" >>"$LOG"
  else
    reds=$((reds + 1))
    echo "push $i: a gate is not green ($reds in a row)" >>"$LOG"
    ((reds < 2)) || { echo "push $i: two reds in a row, stopping" >>"$LOG"; exit 1; }
  fi
  sleep 90
done
```

This is the script that ran from push 8, with the paths and the branch read from variables, and the marker of `.config/tasks.toml` no longer removed. It commits as the identity of the clone, which was `snregales-agent`. The classifier was tried on 4 red pushes before it ran: it named pushes 6 and 7 capacity reds, and pushes 3 and 4, which held a 503, other reds.

</details>

Assisted-by: Claude:claude-opus-5-5
