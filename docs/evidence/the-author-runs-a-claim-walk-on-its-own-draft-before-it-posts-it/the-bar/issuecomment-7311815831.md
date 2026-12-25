## Answer

A **trial** is one attempt at a recorded step under one **arm**: today, or today with one lever. A lever passes when its trials cost less than today's trials by more than the spread between trials explains, and when they still deliver each known item that today's trials deliver.

### The bar

- **The unit is one step:** a piece of agent work that starts from a commit and a prompt, and ends in a result that a check can compare.
- **A lever passes at a measured saving of 13% or more**, over 12 trials in each arm. That is a one-sided test at 5%, with a spread of ±21% for each trial. A lever that truly saves 20% passes 83 times in 100. One that saves 10% passes 33 times, and one that saves nothing passes 5 times. The rank is the measured saving.
- **The guard is the known items.** The lever arm delivers each known item that the today arm delivers.
  - A post pass: each breach that its comment named.
  - A build: a green `mise run check`, `lint` and `test`, and each item of the agreed spec, which a judge ticks on the diff.
- **A startup lever's saving is computed:** the tokens that it drops, times the responses of each recorded session, at the cache-read price. Its trials check only the known items, and that their price is not provably above today's.
- **The price** stays the API price of the map: input ×1, cache write ×1.25 or ×2, cache read ×0.05, output ×5.

### The fixture

- **One fixture serves every lever**, so their savings rank on the same work.
- **4 recorded steps, 3 trials each:**
  - the 2 latest builds near the median price of a build (2.1M with their subagents) that had an agreed spec. A trial forks the recorded session at the person's "agree", in a worktree at the commit that the branch held then.
  - the 2 latest post passes that found at least one breach. A trial runs at the head of the pull request that the pass read.
- **Each trial runs under a scratch `HOME`** that holds a frozen copy of `~/.claude`. A lever arm is that copy with one change.
- **One today arm serves every lever.** It runs again when Claude Code changes version.
- **Grillings stay out.** Their rounds hold 1.1-3.3% of the price, so only the computed startup levers reach them.

4 arms of 12 trials cost about 58M of price: 1.3 days at the 46M a day of the window. That is an estimate from the medians.

[Can a recorded session be cut at a person's message and resumed as a trial?](https://github.com/kalonji-tools/purba/issues/1377) probes the fork. It blocks the three prototypes.

### The data

| step kind | share of the price | median of one |
|---|---:|---:|
| build segment of a main session | 47.6% | 0.66M |
| post pass subagent | 20.3% | 0.34M |
| write-up segment | 9.4% | 0.22M |
| research subagent | 5.3% | 0.60M |
| critique subagent | 4.6% | 0.74M |
| grilling round | 1.1-3.3% | 0.06M |

- **Source:** [`research/step-kinds`](https://github.com/kalonji-tools/purba/tree/23292c930ea3e60d42c81d01414d7a2869e7015a/research/step-kinds) holds the scripts and the reports. It covers 1,750M of price over 375 main sessions, from 2026-10-25 to 2026-12-01.
- **The `/wayfinder` sessions spend on builds.** Sessions that start with `/wayfinder` take 65% of the tokens. The price inside them goes to builds: their grilling rounds hold 1.1-3.3%.
- **The spread** comes from the 9 pairs of trials with the same prompt in [the Graphify runs](https://github.com/kalonji-tools/purba/blob/aa1154dcdf9603ee207af3ace4c06ca2fd466b34/research/graphify-prototype/runs.tsv). The logarithm of one trial's cache reads has a standard deviation of 0.21.

### Unmeasured

- The spread of a build. Only post passes were measured. The first today arm measures it.
- Whether the fork works. The probe answers that.

Assisted-by: Claude:claude-opus-5-5
