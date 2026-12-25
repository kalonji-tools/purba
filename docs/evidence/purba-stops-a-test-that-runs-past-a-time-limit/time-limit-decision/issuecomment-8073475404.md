## Spec

**purba stops a test that runs past a time limit.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1782#issuecomment-8073449047), from one criterion: without a limit, processes keep running. Each purba line below is at `d1cb1ac6`. No line of `crates/` changes.

1. **One new record holds the decision, as [a new question gets a new record, L43](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L43) asks.** No title of the 177 records on `main` names a time limit: `git ls-tree --name-only d1cb1ac6 docs/decisions/ | grep -i -E 'timeout|time-limit|limit|hangs|runs-past'` prints nothing. The new record and [Execution runs the modules of a run](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/execution-runs-the-modules-of-a-run.md) link each other, each in one line, as the record of the workers does at [L49](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L49). The draft title is "purba stops a test that runs past a time limit".
   - **Decision Outcome.** Reach: `crates/**`. Area: execution. purba stops a test that runs past a time limit. Without one, a test that hangs while nobody sends an interrupt keeps the run and its processes alive. No build lands on today's execution, and the talk of the shape of execution decides when the build lands.
   - **Considered Options.** Stop no test, as `main` does: a Ctrl-C, the cancel of a CI or its job limit ends a test that hangs, and with nobody to send one, the run never ends.
   - **Downside.** A test that passes slowly can fail at the limit; a judgement, and the details pick the default. A time limit that purba's process holds cannot end a process that outlives purba after SIGKILL, as the probe's case D shows. [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821) decides that.
   - **Confirmation.** No command checks it yet. [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decides how, after [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812). [Which part holds each job of execution, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it. [Does purba stop a test that runs past a time limit?](https://github.com/kalonji-tools/purba/issues/1782) decided this record.
   - **Evidence.** A copy of the probe (`probes.sh` and its output), of the answers comment and of this spec.

| fact that the person weighed | source |
|---|---|
| `main` has no timeout of a test | [the record of the parts, L61](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L61) |
| a test that hangs stops only on an interrupt: its line reads `interrupted`, and each later test reads `unreached`; after a second interrupt, no process of the run is left | the probe's cases A, B and C, in [the SIGKILL issue](https://github.com/kalonji-tools/purba/issues/1821) |
| after SIGKILL to purba alone, its zygote and the test's process stay alive | the probe's case D, in [the SIGKILL issue](https://github.com/kalonji-tools/purba/issues/1821) |
| GitHub Actions sends the step's entry process SIGINT, SIGTERM 7.5 s later, and SIGKILL 2.5 s after that | [the interrupt record, L18](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L18) |
| the jobs of purba's own CI end at limits from 5 to 40 minutes | [`ci.yml` L64](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.github/workflows/ci.yml?plain=1#L64), [L317](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.github/workflows/ci.yml?plain=1#L317) |
| cargo-nextest, `go test`, Jest and Vitest stop a test that hangs; the core of pytest does not | [the survey of failures, L126-L129](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/evidence/a-blocked-test-has-no-outcome/runner-failure-survey/test-runner-failures.md?plain=1#L126-L129), [L102](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/evidence/a-blocked-test-has-no-outcome/runner-failure-survey/test-runner-failures.md?plain=1#L102) |
| CPython's own test runner stops a test after `--timeout` seconds, and its two CI modes set 600 s and 1,200 s | [`cmdline.py` L234-L237, L474, L481 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/cmdline.py#L234-L237) |
| a test that hangs is the eighth of ten kinds of failure in the trackers of runners | [the survey of failures, L354](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/evidence/a-blocked-test-has-no-outcome/runner-failure-survey/test-runner-failures.md?plain=1#L354) |
| to end a test needs no new crate: `libc` has `kill`, `waitpid` and `poll`, and `std` has `time::Instant` | [`.config/needs.toml` L13](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.config/needs.toml?plain=1#L13) |

**Disclosed:**

- The title says "a time limit", as the issue does. [The record of a run, L42](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L42) and [the record of configuration, L86](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L86) say "the timeout of a test". `CONTEXT.md` holds neither word: `git show d1cb1ac6:CONTEXT.md | grep -i -E 'timeout|time limit'` prints nothing. On "agree", the details issue gets one more bullet: the word, and its line in `CONTEXT.md`.
- The title says "stops", though `main` stops no test, as the record of an async test says "runs" before any build.
- [The record of the parts, L61](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L61) keeps "A test that hangs has no timeout yet". It stays true until the build.
- The criterion is the person's own words. No probe waited for a run that gets no signal: the probe's test sleeps 3,600 s, and each case sent its signal after 3 s.


> [The claim walk on the draft of #1823](https://github.com/kalonji-tools/purba/pull/1823) found five breaches in this spec, after it posted. The record corrects each one that it repeats, and the pull request asks the person about each under "What you must decide".
>
> - Item 1, "No title of the 177 records": `docs/decisions/` holds 176 records and `.template.md`.
> - The fact table, "the eighth of ten kinds of failure": the survey ranks 15 kinds.
> - Disclosed, "the record of configuration, L86 … say 'the timeout of a test'": L86 says "the timeout".
> - Disclosed, "as the record of an async test says 'runs'": it links no line.
> - Item 1, Downside, "as the probe's case D shows": that a limit in purba's process cannot end them is a judgement, and the spec does not say so.


> [Post pass 1 of #1823](https://github.com/kalonji-tools/purba/pull/1823) found three more breaches in this spec. The record corrects each one, and the pull request asks the person about each under "What you must decide".
>
> - The fact table, "to end a test needs no new crate": `.config/needs.toml` L1-L2 says that each of its lines is a need that no call to std or to a crate that purba holds meets.
> - Item 1, Considered Options, "its job limit ends a test that hangs": no source decides it.
> - The fact table, "the jobs of purba's own CI end at limits from 5 to 40 minutes", and Disclosed, "the probe's test sleeps 3,600 s, and each case sent its signal after 3 s": the first links two jobs only, and the second links no line of `probes.sh`.
