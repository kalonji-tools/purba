## Resolution

### The evidence: oxitest ran this failure three times, not once

| | |
|---|---|
| `#2166` | *"The benchmark workflow measures nothing — a stale corpus, an unfinished dogfood arm, and a silent baseline"* — closed `COMPLETED` |
| `#1828` | `benchmarks/profile.sh` drives everything through `OXITEST_PROFILE=1`, **read nowhere in `src/` or `python/`** — *"it reports success having measured nothing"* |
| `#2178` | *"Split benchmarks.yml into the Performance Gate and the Release Performance Report"* — ⚠️ **still OPEN on a frozen repo. The Performance Gate was never built.** |

**The workflow as it stands:** triggers only on `push: tags: v*` and `workflow_dispatch` — never on a PR, never on `main`. Its baseline step is *"Download previous baseline"* with `continue-on-error: true`, falling back to *"No previous benchmark run found — skipping baseline."* ⚠️ **Its only `exit 1` is for a malformed input parameter. It cannot fail on a regression.**

⚠️ **And a third defect neither issue named: `benchmarks/results.json` carries no environment metadata whatsoever** — raw hyperfine output, no CPU, cores, RAM, kernel, image, or commit — while the job is `runs-on: ubuntu-latest`, a **floating label over rotating hardware**. So the baseline compares **two runs on two different, unrecorded machines**. That defect cannot be fixed by making the baseline fresher or louder.

**The one case where measurement worked is the most useful datum in the corpus.** A proposed clone-reduction refactor measured **~0.5 ms across a 1000-test run against a σ of 6.0 ms on that same run** — ⚠️ **the entire proposed win was 12× below the harness's own noise, and survived a 10× error in the estimate.** It was refused. The only reason anyone could tell is that σ had been measured. Note the contrast: **that measurement was taken locally, on a documented machine, with nothing else running.** The CI one records nothing.

## Answers

**1. The shape list is open; the *signal* list is three.** Sorting by completion signal rather than intent collapses the taxonomy. [#16](https://github.com/kalonji-tools/purba/issues/16)'s failure-report milestone is a fourth *shape* whose signal is **green** — the brokenness sits in the fixture, and the assertions on the rendered output pass.

| signal | shapes carrying it | mechanical? |
|---|---|---|
| **green** | additive · failure-report | yes |
| **green + an invariant held** | replacing (coverage unmoved) | yes |
| **a measured delta beyond noise** | performance | **no** |

⚠️ **A new shape is admitted only when it brings a signal none of these three provide.** Shapes proliferate by intent — ergonomics, economy, retirement, parity — and every one of them lands on a signal that already exists. This is the test that stops the taxonomy growing without one.

**2. Task two is invariant; the artifact varies.** Every milestone commits its **acceptance artifact** at task two — a desired-state suite for the three test-shaped signals, a **pre-registered measurement plan** for performance. This keeps [#16](https://github.com/kalonji-tools/purba/issues/16)'s framing intact across all shapes rather than carving an exception: **the diff is the input, not the output**, and the human approves at task two, on the artifact, not at the end on the result.

**3. ⚠️ A measured noise floor is an ENTRY condition — a performance milestone may not open without one.** Not an exit condition. Required before opening: **a measured noise floor (σ) for the metric · a fresh corpus · a baseline that is a recorded fact, not "the last run" · a pre-registered minimum detectable effect.** The clone case is why the noise floor specifically: ⚠️ **below σ the sign of the result is arbitrary, so a gate reading a sub-noise delta is a random number generator wearing a CI badge.** Measuring first and deciding what it means afterwards is precisely what produced three workflows that reported success having measured nothing. ⚠️ **Stated cost: this makes performance milestones expensive to start, and purba may not have one for a long time. That is the correct outcome — oxitest had three and none decided anything.**

**4. Shape is declared at task one, alongside the pin** — and a performance milestone's task one carries its noise floor too. The shape determines whether task two is a suite or a measurement plan, so inferring it later means task two was written under a guess. ⚠️ Inferring shape from the artifact reintroduces exactly the undecidability that removed the word *"cleanly"* in [#5](https://github.com/kalonji-tools/purba/issues/5).

## Equipment identity

⚠️ **Pre and post must run on identical equipment, and identity across time is unachievable on shared runners** — you cannot make run N and run N+50 identical. Two mechanisms, both required:

- **(a) Same-run paired measurement.** Both arms are built and run back to back in one job on one machine. ⚠️ **Identity becomes structural rather than promised** — same machine, same minute, same thermal state. This is exactly the comparison arm oxitest never built, which is why `#2178` is still open.
- **(c) A recorded environment block, and a comparison against a differently-shaped environment is REFUSED, not reported.** A refusal is decidable; a judgement about "close enough hardware" is not — the standing rule from `oxitest#2205`.

The block records: **architecture · CPU model · core count · RAM · OS and kernel version · runner image · toolchain versions (rustc, Python, hyperfine) · build profile · warmup and run counts · the commit SHA of each arm.**

Dedicated or self-hosted hardware was considered and **rejected as the starting point** — it is infrastructure to maintain and it still does not survive its own hardware being replaced. It becomes worth revisiting only if same-run pairing proves impossible for some metric.

## What this hands to other tickets

⚠️ **[Design the candidate-runner harness](https://github.com/kalonji-tools/purba/issues/17) inherits the same-run pairing requirement** — a harness that checks out a candidate at its pin must also be able to build and run two arms in one job. And [#22](https://github.com/kalonji-tools/purba/issues/22)'s answer stands on this one: **an agent hands back at the milestone's completion signal, and this ticket has now said what those signals are.**
