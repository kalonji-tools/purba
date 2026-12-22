## Question

**purba is always strict. What does that mean, and which checks can exist under it?**

Spun out of a correction to [Decide the distilled feature set](https://github.com/kalonji-tools/purba/issues/10), which had **refused strict mode on a bad argument** — that pytest shipping `strict` in 9.0 "neutralised" it, and that `oxitest#2205`'s finding of **7 of 11 defective mechanisms** counted against the mode. ⚠️ **The first is an argument about differentiation, not need. The second is evidence about detectors, not about the mode they serve.** Both are withdrawn.

## Settled, and not open here

⚠️ **Strict is a founding premise carried from oxitest, and it is NOT a dial. purba is always strict — strict is the de facto and only mode. There is no `--strict=abort|enforce|off` and no off switch.**

⚠️ **The reasoning matters for everything below: if strict is the premise, a dial that turns it off is precisely the decay path, with a flag on it.** oxitest shipped three modes; `oxitest#2205` then found seven of eleven mechanisms defective. **A dial makes a broken check survivable, which is why it survives.**

⚠️ **And always-on RAISES `#2205`'s bar rather than lowering it. With no escape hatch, every strict check must be decidable — because there is nowhere to escape to. A check that cannot decide cannot exist at all.**

## What oxitest measured — the inputs

| | |
|---|---|
| strict mechanisms audited by `oxitest#2205` | **11** |
| found **defective** | ⚠️ **7** |
| `unused-fixture` | ⚠️ **undecidable** under the `fx` proxy |
| the rule that killed them | *a detector good enough to suggest is not thereby good enough to gate* |
| oxitest's modes | `abort` · `enforce` · `off` — ⚠️ **the `off` that this ticket removes** |
| oxitest's own test rule under `abort` | **every `assert` needs a message** |
| repairs on the prototype | `#2200` closed `NOT_PLANNED`; `#2206` carries them — ⚠️ **on a frozen repo, so they will never land** |

⚠️ **The seven defective mechanisms were never repaired anywhere. purba inherits the question, not an answer.**

## Decide

1. ⚠️ **What is the admission test for a strict check, given there is no `off`?** The starting proposal is `#2205`'s rule made absolute: **a check may exist only if it is decidable** — never merely suggestive. **State it precisely enough to reject a check with it**, because seven mechanisms passed a weaker version of this bar and should not have.
2. **Which checks does purba actually have on day one?** ⚠️ **[#10](https://github.com/kalonji-tools/purba/issues/10) settled that the public surface is empty until a candidate is pinned — so the honest answer may be "very few", and that is not a failure.** Name the ones the skeleton itself requires.
3. ⚠️ **What happens to a check that turns out to be undecidable *after* it ships?** With no dial, there is no graceful degradation — the options are to fix it, delete it, or demote it from a gate to a suggestion. **Decide the demotion path now, because a project that cannot demote a broken check will grow a dial to survive one.**
4. **Is "suggestion" a supported output at all, or only gates?** `#2205`'s rule implies two tiers — things that gate and things that suggest. ⚠️ **[#21](https://github.com/kalonji-tools/purba/issues/21) already used exactly this split for the record-and-code rule: record+code together is a gate; "this code may need a record" is a suggestion only.** Same shape, and worth being one mechanism rather than two.
5. **Where does strict live in the architecture?** A property of the whole, a phase of the pipeline, or a set of independent checks with no shared machinery? Feeds [Design the architecture](https://github.com/kalonji-tools/purba/issues/29).
6. ⚠️ **Which of oxitest's eleven should exist at all under no-off-switch?** This replaces an earlier question that asked *"what does strict mean for a user's suite, since a framework with no off switch is one you cannot try"*. ⚠️ **That premise was FALSIFIED by the code — see the measured taxonomy below. Incremental migration works.** The real question is narrower and harder.

## ⚠️ Measured: what oxitest's strict actually checks, and why the incremental-migration worry was wrong

`src/strict.rs` — **all eleven violations are scoped to a `node_id`** (`PerTestViolation`, plus one suite-level config check). ⚠️ **There is no run-level "your repo is not strict enough" gate.** So strict's blast radius is exactly what purba **collects**, and collection is path-scoped.

⚠️ **Therefore pytest and purba co-exist, and migration by test, module or package works.** Point purba at `tests/new/` and strict judges `tests/new/` only. The runners are mutually invisible: purba ignores `conftest.py` entirely since `#2168` deleted the walk, and pytest ignores purba's declaration files. **The only interference risk is pointing both at the same path, which is a user error.**

Sorting the eleven is what surfaces the real problem:

| violation | what it is |
|---|---|
| `TestReturnsValue` · `InvalidModuleMark` · `MissingMarkReason` · `MarkerNoDescription` | **framework contract** — purba refusing ambiguity in its own inputs |
| `UnusedFixture` | ⚠️ **undecidable** under the `fx` proxy (`#2205`) |
| `BareAssert` · `BroadFixtureType` · `DictParametrize` · `ModuleLevelDef` · `MissingReturnAnnotation` · `SingleCaseParametrize` | ⚠️ **style opinions about how someone writes tests** |

⚠️ **Six of eleven are style rules. Under always-on with no dial, purba imposes them on every user forever with no escape** — `BareAssert` means every `assert` in a stranger's suite needs a message. **A defensible house rule for purba's own tests; a strong claim to make about someone else's.**

**So decide, per class:** does a framework-contract check and a style check have the same standing under always-on? ⚠️ **If they do not, that distinction — not a dial — is the thing that makes always-strict liveable, and it must be a property of the check rather than a flag on the run.** If they do, say so and accept that purba ships six opinions as hard errors.
