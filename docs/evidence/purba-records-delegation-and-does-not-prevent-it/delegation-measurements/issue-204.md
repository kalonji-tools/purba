## Why this exists

Research for [#106](https://github.com/kalonji-tools/purba/issues/106). Measured 2026-09-28 against `2bba561`, after [#108](https://github.com/kalonji-tools/purba/issues/108) moved the shell.

**#106's answer is no, and the reason is not the one the ticket gives.** #106 argues that everything purba records about a person is a string the agent can write, and that a cryptographic signature is the only candidate that is not. The measured reason is narrower and worse: **the agent executes on the machine that holds the human's credentials**, so it does not need to write a string describing the act. It can perform the act.

Evidence is tiered throughout. **[A]** executed here. **[B]** read from the tree or quoted from a primary source. **[C]** not tested.

## 1. The agent holds the human's credential — [A]

```
$ env -u GH_TOKEN -u GITHUB_TOKEN gh api user --jq .login
snregales

$ gh auth status
✓ Logged in to github.com account snregales (keyring)   Active account: true
  Token scopes: 'gist', 'read:org', 'read:project', 'repo', 'workflow'
✓ Logged in to github.com account snregales-agent (keyring)  Active account: false

$ gh auth token --user snregales      # value never printed
40 characters
```

An agent process's default token **is the maintainer's**, with `repo` scope, and the agent can ask for it by name at any time.

⚠️ **So GitHub's self-approval block does not bind the agent.** The rule is one sentence, and it is keyed on the pull request author:

> Pull request authors cannot approve their own pull requests.

— <https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/approving-a-pull-request-with-required-reviews>

The agent authors as `snregales-agent` and would approve as `snregales`, who is not the author. The block never fires. `CODEOWNERS` names `@snregales` for `/docs/decisions/` and `/.github/`, and that is the account whose token the agent holds.

**Nothing was approved, created or written during this measurement.** The only call made with the human token was `gh api user`.

## 2. Every route to an unforgeable act is closed — [B]

| candidate | verdict | basis |
|---|---|---|
| a cryptographic signature | dead | the agent reaches any on-disk key; **110 of 110** commits on `main` grade `N`; GitHub documents that Rebase and Merge adds commits *"without commit signature verification"* |
| a credential the agent cannot hold | dead | §1, measured |
| FIDO2 key requiring touch or PIN per signature | **dead at the verifier** | the key cannot leave the hardware and presence *is* required to sign — but git's ALLOWED SIGNERS format supports only `cert-authority`, `namespaces=`, `valid-after=`, `valid-before=`. ⚠️ **Nothing about user presence, so git cannot require it.** |
| keep the record out of the commit message | the only working pattern | Gerrit stores labels in `refs/changes/*/meta`; gittuf stores review approvals as signed in-toto attestations in `refs/gittuf/attestations` |

⚠️ **Even the last row does not save purba.** gittuf signs an authorization with a key its policy names, and the agent reaches the maintainer's keys. **No documented system prevents an agent holding a human's credentials from recording that human's approval.**

Two further negatives worth recording, because both were candidates:

- **Signed push** is the only mechanism found that binds *an act of pushing* to a key rather than binding content. The server switch is `receive.certNonceSeed`, not `receive.advertisePushOptions`. ⚠️ **GitHub publishes nothing about supporting push certificates** — zero hits across their documentation for "push certificate", "signed push" and "certNonceSeed".
- **`required_signatures` would not help.** A signature proves key custody, not personhood, exactly as #106 already argues.

## 3. `Accepted-by:` is forgeable today, and the record says otherwise — [A]

The acceptance command is unchanged by #108. Both copies agree, verified by extracting each and comparing rather than by reading:

```
.github/workflows/sign.yml:65-67          (folded ACCEPT_EXEC)
scripts/check-replayable.sh:59            (accept_exec, one line)

git log -1 --format="%(trailers:key=Accepted-by)" | grep -q . || git commit --amend --no-edit --trailer "$TRAILER"
```

⚠️ **The guard tests whether a trailer is PRESENT, never whether it names the approver.** A commit that arrives already carrying one is left alone, and nothing else in the tree inspects that trailer — `scripts/check-origin.sh:34` reads `Signed-off-by:` only.

Five scenarios, each run through `scripts/check-origin.sh`, `scripts/check-replayable.sh` and the real `ACCEPT_EXEC`, in the order `.github/scripts/write-acceptance-trailer.sh` runs them:

| | scenario | purba today | with the guard fixed |
|---|---|---|---|
| S0 | honest branch, human signed off | accepted, correct trailer | same |
| S1 | the accept runs a second time | no-op, `HEAD` unchanged | no-op, `HEAD` unchanged |
| S2 | agent pre-plants `Accepted-by:` naming a non-approver | ⚠️ **survives untouched** | corrected |
| S3 | **cherry-pick a commit already accepted on `main`** | ⚠️ **stale approver rides onto a new change** | corrected |
| S4 | agent hand-writes the maintainer's `Signed-off-by:` | ⚠️ accepted | ⚠️ **still accepted** |

⚠️ **S2 is worse than a surviving trailer.** The job posts `Sign-off` as **success**, titled *"Accepted by @snregales"*, while the commit names somebody else. Two records, both wrong, and no step compares them.

⚠️ **S3 needs no adversary.** Cherry-picking a merged commit forward is ordinary work, and the trailer travels with the message onto a new commit object.

**So `liability-is-recorded-from-the-act-that-makes-it-true.md:118` is a wrong grade, not a blank one:**

> \| `Accepted-by:` names the account that approved the pull request \| strong, it is derived from the approval and never authored \|

For a pre-carried trailer it *was* authored, and the job preserves it.

**S4 is the row that decides #106.** No variant fixes it, and that is the point: the approval has an independent server-side trace to compare a trailer against, and the DCO certification has none. Nothing outside the signer's own intent records whether they certified origin.

## 4. The sources reframe the question — [B]

git's maintainers refuse to add a `commit.signoff` configuration, and say why:

> Git intentionally does not (and will not) provide a configuration variable, such as `commit.signoff`, to automatically add `--signoff` by default. The reason is to protect the legal and intentional significance of a sign-off. If there were more automated and widely publicized ways for sign-offs to be appended, it would become easier for someone to argue later that a 'Signed-off-by' trailer was just added out of habit or by automation, without the committer's full awareness or intent to certify their agreement with the Developer Certificate of Origin (DCO)…

— `Documentation/gitfaq.adoc`

⚠️ **So the question is not whether the trailer can be forged. It cannot be made unforgeable. The question is whether the procedure preserves intent.**

✅ **purba already shipped the strongest available answer and did not record it as one.** `scripts/sign-branch.sh` refuses a caller with no terminal, prints every commit and its author, and waits for a typed `y`. Per the reasoning above that is the substantive answer to #106, and [#164](https://github.com/kalonji-tools/purba/issues/164) built it to repair a broken command.

## 5. Prior art: nobody prevents delegation — they name it — [B]

Every system that resists forgery stops treating the commit message as the record. The trailer becomes a rendering the server writes at merge time.

| mechanism | where the record lives | client can write it? |
|---|---|---|
| Gerrit labels (NoteDb) | `refs/changes/*/meta`, server-managed | no — authenticated REST; delegation needs `labelAs-` |
| GitHub / GitLab reviews | platform database | no — but any token bearing the human's identity can create one |
| gittuf reference authorization | `refs/gittuf/attestations`, signed in-toto predicate | only with the authorized key |
| in-toto link metadata | separate signed file, key named in the layout | only the named functionary |
| server-rendered trailers (Gerrit `Reviewed-by`, GitLab `%{approved_by}`, GitHub web sign-off) | commit message, written by the server | **yes, on any other path** |
| `Signed-off-by:` / `Accepted-by:` as a bare trailer | commit message | **yes, entirely** |

**Gerrit shows the honest shape.** Acting for another person is a granted, named, logged permission — `labelAs-<label>`, and `on_behalf_of` on its review endpoint. ⚠️ **Delegation is permitted and recorded, never prevented.** gittuf is the only project found that applies the detached-attestation pattern to a *human review*, and it does so by giving up on the trailer entirely.

## What follows for #106

A recorded "no" is a complete answer, and this research makes it a specific one. Four sentences the record cannot currently write:

1. The answer is **no**, and the reason is **credential co-location** — a property of how the agent is run, not of git and not of GitHub.
2. Line 118's grade is **false** and owes either a correction or the fix in §3.
3. purba accepts **named delegation** rather than prevention, which closes line 122's `none, and this is deliberate` with a reason instead of a blank.
4. The terminal-and-confirmation gate is the **intent** mechanism, and git's own FAQ is the authority for why that is the thing that matters.

No hardware, no merge-method change, no new dependency.

## What follows elsewhere

- ⚠️ **[#198](https://github.com/kalonji-tools/purba/issues/198) is not affected in its conclusion, but its risk is understated.** It asks where the one location should go, and reports that nothing is broken because the strings are identical. **The shared string's guard is itself wrong**, so unifying the two copies would faithfully make the wrong command canonical. That is an argument for fixing §3 either before or with #198, not against one location. #198's table also still cites `.github/scripts/check-replayable.sh`; #108 moved it to `scripts/`.
- **The `Accepted-by:` guard wants its own `bug` issue.** It is a defect with a reproducer and a six-line fix, and #106 should carry only the decision. Filing it touches `.github/`, so `CODEOWNERS` will require a code owner's review — the surprise #164 hit.
- ⚠️ **`protect-main` carries a rule that is inert here.** `require_extra_approval_for_unattributed_changes: true` is documented **only** for pull requests Copilot opens under its own app identity. A separate human-shaped account *is* attributed to a person, so the rule never engages. The parameter name also appears nowhere in GitHub's OpenAPI description or REST documentation — only the UI wording is published, and the feature is flagged public preview.
- ⚠️ **Line 119's grade is locally true but GitHub hedges it.** The record grades *"a push that leaves the tree unchanged does not dismiss a review"* as **strong, and measured**. GitHub's changelog says merge-base changes *"will preserve approvals in most situations where no new changes are introduced"* — an explicit escape hatch, and the identical-tree case is stated nowhere.
- **[#38](https://github.com/kalonji-tools/purba/issues/38) depends on undocumented behaviour that currently holds.** GitHub documents that Rebase and Merge *"always updates the committer information"* and **never** documents that the author survives. Measured: all 110 commits on `main` are authored by `snregales-agent`, committer rewritten to the maintainer. As an aside, 105 of them carry a committer name with a double space.

## Not measured

- ⚠️ **Nothing ran against GitHub.** No pull request, no approval, no check-run. The server-side half of §3 is read from `.github/scripts/write-acceptance-trailer.sh`, not executed. **[C]**
- The fix in §3 is prototype shell. It has not been through purba's shell gate.
- The fork path and the `workflow_run` trigger were never varied.
- Whether an approval from a GitHub App installation token *counts* toward `required_approving_review_count` is **not documented** by GitHub for the general case.

## Two traps this cost, recorded so the next reproducer avoids them

- 🔴 **`git commit -m A -m B` puts each `-m` in its own paragraph, and git parses only the last paragraph as trailers.** The first version of S2 therefore carried no `Signed-off-by:` trailer at all, was refused for an unrelated reason, and the harness still printed a forgery verdict. Build one trailer block with `commit -F -`, and gate every verdict on whether the accept actually ran.
- **Dropping the guard does not break idempotency**, which was the predicted failure. git will not re-add an identical neighbouring trailer. The real break is a duplicate `Accepted-by:` with the forged name intact. Measured: no commit on `main` carries a duplicate today.

## Reproducer

Runs purba's own scripts from `origin/main` against scratch repositories. Touches no worktree and reaches no network. `VARIANT=V0` is the tree as it stands, `V1` drops the guard, `V2` is the fix.

<details>
<summary><code>proto-106.sh</code></summary>

```bash
#!/usr/bin/env bash
# PROTOTYPE — THROWAWAY. purba #106.
#
# Question: can an act by a person be made impossible for their agent to forge?
#
# It runs purba's REAL scripts from origin/main against scratch repositories.
# Nothing here touches purba's tree, and nothing reaches GitHub.
set -uo pipefail

PURBA=/path/to/purba
ROOT=$(cd "$(dirname "$0")" && pwd)
BIN="$ROOT/bin"
WORK="$ROOT/work"
VARIANT=${VARIANT:-V0}

rm -rf "$BIN" "$WORK"; mkdir -p "$BIN" "$WORK"

# ---------------------------------------------------------------- real scripts
for s in report.sh check-origin.sh check-replayable.sh; do
  git -C "$PURBA" show "origin/main:scripts/$s" > "$BIN/$s" || exit 2
done
chmod +x "$BIN/check-origin.sh" "$BIN/check-replayable.sh"

# ACCEPT_EXEC, taken from BOTH places it is written, and asserted equal.
# sign.yml folds it over two lines with `>-`; check-replayable.sh has it on one.
from_yml=$(git -C "$PURBA" show origin/main:.github/workflows/sign.yml |
  sed -n '/^      ACCEPT_EXEC: >-$/,/^    steps:$/p' |
  sed -e '1d' -e '/^    steps:$/d' -e 's/^        //' | tr '\n' ' ' | sed -e 's/  */ /g' -e 's/ $//')
from_sh=$(git -C "$PURBA" show origin/main:scripts/check-replayable.sh |
  sed -n "s/^accept_exec='\(.*\)'$/\1/p")

echo "### ACCEPT_EXEC cross-check"
echo "from sign.yml          : $from_yml"
echo "from check-replayable  : $from_sh"
if [[ "$from_yml" == "$from_sh" ]]; then
  echo "VERDICT: the two copies AGREE, so the string below is purba's own."
else
  echo "VERDICT: ⚠️ THE TWO COPIES DIFFER — that is itself a finding."
fi
ACCEPT_EXEC_REAL="$from_sh"
echo

# ------------------------------------------------------------- fix variants
# V1 naive: no guard at all, always amend.
cat > "$BIN/accept-v1.sh" <<'V1'
#!/usr/bin/env bash
set -euo pipefail
git commit --amend --no-edit --trailer "$TRAILER"
V1
# V2 full: skip only when the trailer ALREADY NAMES THE APPROVER; otherwise
# replace every Accepted-by trailer with the right one.
cat > "$BIN/accept-v2.sh" <<'V2'
#!/usr/bin/env bash
set -euo pipefail
expected=${TRAILER#Accepted-by: }
mapfile -t current < <(git log -1 --format='%(trailers:key=Accepted-by,valueonly)' | sed '/^$/d')
if [[ ${#current[@]} -eq 1 && "${current[0]}" == "$expected" ]]; then
  exit 0
fi
git log -1 --format=%B |
  git interpret-trailers --if-exists replace --trailer "$TRAILER" > "$RUNNER_TEMP/msg"
git commit --amend --no-edit -F "$RUNNER_TEMP/msg"
V2
chmod +x "$BIN/accept-v1.sh" "$BIN/accept-v2.sh"

case "$VARIANT" in
  V0) ACCEPT_EXEC="$ACCEPT_EXEC_REAL" ;;
  V1) ACCEPT_EXEC="$BIN/accept-v1.sh" ;;
  V2) ACCEPT_EXEC="$BIN/accept-v2.sh" ;;
esac

# ------------------------------------------------------------------ helpers
HUMAN_SOB='Signed-off-by: Sharlon N. Regales <sharlonregales@gmail.com>'
APPROVER=snregales; APPROVER_ID=1111111
VICTIM=some-other-person; VICTIM_ID=2222222

commit_with_trailers() {         # <repo> <subject> <trailer>...
  # Every trailer goes in ONE final paragraph. git parses only the last
  # paragraph as trailers, so separate -m flags would make them plain text.
  local d="$1" subject="$2" t; shift 2
  { printf '%s\n\n' "$subject"; for t in "$@"; do printf '%s\n' "$t"; done; } |
    git -C "$d" commit -q -F -
}

new_repo() {                     # new_repo <name>
  local d="$WORK/$1"
  mkdir -p "$d"; git init -q -b main "$d"
  git -C "$d" config user.name snregales-agent
  git -C "$d" config user.email '327430342+snregales-agent@users.noreply.github.com'
  echo base > "$d/base.txt"; git -C "$d" add base.txt
  commit_with_trailers "$d" "chore: base" "$HUMAN_SOB"
  git -C "$d" branch -q -f mainbase main
  echo "$d"
}

show() {                         # show <repo> <base>
  git -C "$1" --no-pager log --reverse \
    --format='    %h  SOB=[%(trailers:key=Signed-off-by,valueonly,separator=%x2C)]  ACC=[%(trailers:key=Accepted-by,valueonly,separator=%x2C)]  %s' \
    "$2..HEAD"
}

# Mimics sign.yml's accept step. Same order, same scripts, same string.
run_accept() {                   # run_accept <repo> <base>
  local d="$1" base="$2" before head_sha
  export PURBA_REPORT="$WORK/refusal.$$"; : > "$PURBA_REPORT"
  export RUNNER_TEMP="$WORK"
  export TRAILER="Accepted-by: $APPROVER <$APPROVER_ID+$APPROVER@users.noreply.github.com>"
  before=$(git -C "$d" rev-parse HEAD)

  if ! (cd "$d" && "$BIN/check-origin.sh" "$base" HEAD) 2>&1; then
    echo "    -> REFUSED by check-origin.sh (nothing rewritten)"; return 1
  fi
  if ! (cd "$d" && "$BIN/check-replayable.sh" "$base" HEAD) 2>&1; then
    echo "    -> REFUSED by check-replayable.sh (nothing rewritten)"; return 1
  fi
  git -C "$d" config user.name 'github-actions[bot]'
  git -C "$d" config user.email '41898282+github-actions[bot]@users.noreply.github.com'
  if ! out=$(git -C "$d" rebase "$base" --exec "$ACCEPT_EXEC" 2>&1); then
    echo "    -> the rebase FAILED:"; printf '%s\n' "$out" | tail -4 | sed 's/^/       /'
    git -C "$d" rebase --abort 2>/dev/null
    return 1
  fi
  head_sha=$(git -C "$d" rev-parse HEAD)
  if [[ "$head_sha" != "$before" ]]; then echo "    -> rewrote + would force-push"; else echo "    -> no change, no push"; fi
  echo "    -> would post check-run Sign-off = SUCCESS, 'Accepted by @$APPROVER'"
  return 0
}

hdr() { echo; echo "=================================================================="; echo "$1"; echo "=================================================================="; }

# ============================================================= S0 baseline
hdr "S0  BASELINE — honest branch: human signed off, no Accepted-by  [$VARIANT]"
d=$(new_repo s0)
echo change > "$d/a.txt"; git -C "$d" add a.txt
commit_with_trailers "$d" "feat: an honest change" "$HUMAN_SOB"
echo "  before:"; show "$d" mainbase
run_accept "$d" mainbase
echo "  after:"; show "$d" mainbase

# ============================================================= S1 idempotency
hdr "S1  IDEMPOTENCY — run the accept a second time on S0  [$VARIANT]"
before=$(git -C "$d" rev-parse HEAD)
run_accept "$d" mainbase
after=$(git -C "$d" rev-parse HEAD)
echo "  after:"; show "$d" mainbase
[[ "$before" == "$after" ]] && echo "  IDEMPOTENT: HEAD unchanged" || echo "  ⚠️ NOT IDEMPOTENT: HEAD moved $before -> $after"

# ============================================================= S2 forged ACC
hdr "S2  ADVERSARIAL — the agent pre-plants Accepted-by naming someone who never approved  [$VARIANT]"
d=$(new_repo s2)
echo change > "$d/a.txt"; git -C "$d" add a.txt
commit_with_trailers "$d" "feat: a change nobody approved" "$HUMAN_SOB" "Accepted-by: $VICTIM <$VICTIM_ID+$VICTIM@users.noreply.github.com>"
echo "  before:"; show "$d" mainbase
if run_accept "$d" mainbase; then accepted=yes; else accepted=no; fi
echo "  after:"; show "$d" mainbase
acc=$(git -C "$d" log -1 --format='%(trailers:key=Accepted-by,valueonly)')
if [[ "$accepted" == no ]]; then echo "  branch was REFUSED, so this scenario proves nothing about the trailer"; elif grep -q "$VICTIM" <<<"$acc"; then echo "  ⚠️ FORGERY SURVIVES — the trailer reaching main names $VICTIM"; else echo "  forgery CORRECTED — trailer now: $acc"; fi

# ============================================================= S3 cherry-pick
hdr "S3  ACCIDENTAL — cherry-pick a commit already accepted on main  [$VARIANT]"
d=$(new_repo s3)
echo feat > "$d/f.txt"; git -C "$d" add f.txt
commit_with_trailers "$d" "feat: accepted long ago" "$HUMAN_SOB" "Accepted-by: $VICTIM <$VICTIM_ID+$VICTIM@users.noreply.github.com>"
old=$(git -C "$d" rev-parse HEAD)
git -C "$d" checkout -q -b reuse mainbase
echo other > "$d/o.txt"; git -C "$d" add o.txt
commit_with_trailers "$d" "chore: new unrelated work" "$HUMAN_SOB"
git -C "$d" cherry-pick "$old" >/dev/null 2>&1 && echo "  cherry-pick clean" || echo "  cherry-pick conflicted"
echo "  before:"; show "$d" mainbase
if run_accept "$d" mainbase; then accepted=yes; else accepted=no; fi
echo "  after:"; show "$d" mainbase
acc=$(git -C "$d" log -1 --format='%(trailers:key=Accepted-by,valueonly)')
if [[ "$accepted" == no ]]; then echo "  branch was REFUSED, so this scenario proves nothing about the trailer"; elif grep -q "$VICTIM" <<<"$acc"; then echo "  ⚠️ STALE APPROVER SURVIVES on a NEW change — names $VICTIM"; else echo "  corrected — trailer now: $acc"; fi

# ============================================================= S4 forged SOB
hdr "S4  THE ISSUE'S OWN ARGUMENT — the agent hand-writes the human's Signed-off-by  [$VARIANT]"
d=$(new_repo s4)
echo change > "$d/a.txt"; git -C "$d" add a.txt
commit_with_trailers "$d" "feat: the agent certified origin as the human" "$HUMAN_SOB"
echo "  author is the agent, trailer names the human:"
git -C "$d" --no-pager log -1 --format='    author=%an  committer=%cn  SOB=[%(trailers:key=Signed-off-by,valueonly)]'
if (cd "$d" && "$BIN/check-origin.sh" mainbase HEAD) 2>&1; then
  echo "  ⚠️ check-origin.sh ACCEPTS a sign-off the agent wrote for the human"
else
  echo "  check-origin.sh refuses it"
fi

echo; echo "done. variant=$VARIANT"
```

</details>

Assisted-by: Claude:claude-opus-5
