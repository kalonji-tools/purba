## Resolution

⚠️ **The reconciliation that dissolves the apparent conflict: "always strict, no dial" and "a small blocking tier" are the same thing, not opposites.** rustc's `forbid` is hatchless **and** essentially unused. **A dial is a runtime switch the user flips; a tier is a fixed property of the check.** purba has no off switch while most checks do not block — and the user still cannot change anything.

## 1. The admission bar: narrow the predicate until it can guarantee its verdict

⚠️ **"Provably zero false positives" is WITHDRAWN — it was a category error.** A check decides a *syntactic* property, where "false positive" is not a meaningful category, or a *semantic* one, where no proof is available. ⚠️ **And the real failure mode is neither: `redundant_clone` was correct when it shipped and became wrong when rustc's MIR changed underneath it. No proof about your own code protects you from that.**

⚠️ **There is no zero-false-positive standard anywhere in rustc or clippy.** `correctness` says its lints *"**should be** free of false positives"* — an aspiration, and not met: `eq_op` carries an open false positive filed **2017-01-22**, and clippy has **529 open** `I-false-positive` issues against **1,874** filed all-time. RFC 2476 is explicit: *"**It is okay if the lint has some false positives** … as long as they don't dominate."*

**The bar is `manual_clamp`'s repair, verbatim:** *"Restrict `manual_clamp` such that it will only trigger if we are able to **guarantee** that `clamp` won't panic at runtime… Then bring it out of the nursery group."* ⚠️ **That is what "provably" should have meant — a property of the predicate, chosen at design time, not a claim about the world.**

⚠️ **rustc's actual bar — a corpus measurement, *"fewer than 10 total affected projects"* via crater over 1.3M crates — is UNAVAILABLE to purba today.** Zero product code, zero users, no pinned candidate. **Adopt it the day a candidate is pinned; until then the predicate bar is the only executable one.**

⚠️ **Calibration to keep: the empirical admission rate for a blocking check is ~1%** — of 116 new clippy lints across 21 releases, **exactly one entered `correctness`**, while 43 of 116 shipped switched off. **Only 8.4% of clippy's 806 lints are deny-by-default; 40.6% are allow-by-default.** If purba's blocking tier is large, that is the anomaly to explain.

## 2. Non-blocking tier: categories in one system, never a parallel channel

⚠️ **rustc already built the alternative and abandoned it.** `rust_2018_idioms` was a suggestion-only group beside a mandatory one, and the dev guide's verdict is blunt: *"**Overall this approach did not seem to work very well, and it is unlikely that we will use the idiom groups in the future.**"* **No 2021 or 2024 idiom group was ever created.**

⚠️ **What worked is `nursery`/`pedantic`/`restriction` — allow-by-default categories IN THE SAME SYSTEM.** The difference that killed the other: **an idiom lint was a second-class citizen in a parallel channel, while a demoted clippy lint stays the same kind of object — same name, same declaration, re-promotable.** `manual_clamp` and `only_used_in_recursion` both went to `nursery` and came back.

⚠️ **Take the mechanism with it: the category IS the level — one token in one macro.** That makes a demotion a **single-token edit** and makes *"a check whose stated severity disagrees with its enforcement"* **inexpressible** — a class of drift purba would otherwise have to police.

## 3. Demotion ships faster than repair, and removed checks leave tombstones

⚠️ **Clippy's backport triage, verbatim:** *"**Moving a lint to a lower group (from warn- to allow-by-default) usually [is worth a backport]. An FP fix usually not (on its own).**"*

⚠️ **The reason is specific to having no hatch. With an escape hatch, the interval between "a false positive is found" and "a fix ships" is an annoyance. In purba it is time during which users cannot build.** That interval is the real liability, and it is measured in **release latency, not check quality** — so demotion must be deliberately faster than repair, and must be a config-shaped change shippable out of band.

**Every demotion states its trigger** — clippy has **161 recorded moves** and each PR names why. The classes observed: *false positives appeared* (`needless_collect`, filed by a downstream user) · *an upstream change broke it* (`redundant_clone`) · *the suggestion was wrong, not the detection* (`significant_drop_in_scrutinee` — applying it *"would create a deadlock"*) · *pre-emptive, before the FPs arrived* (`empty_enums`) · *value for money* (`nonminimal_bool`, demoted after crater found only ~36% of 19,120 suggestions non-trivial at **22% of clippy's entire instruction count**).

**Tombstones.** A removed check keeps its name and states why it died — rustc's `register_removed(name, reason)` has **64 entries**. ⚠️ **purba has no per-site suppressions to break, but it will have documentation, CI configs, changelogs and issue references naming a check** — and `check "foo" was removed: it could not distinguish X from Y` costs the same to emit as `unknown check "foo"`.

## 4. Two independent axes; `unknown` is a coverage report

⚠️ **"Suggestion is a property of the verdict" is WITHDRAWN.** The collapse destroys the distinction clippy ranks as its most important — 🟧 *"Suggestion causes bug — **Unacceptable, as this may have disastrous consequences**"* sits **two full tiers above** 🟩 *"False positives — **the easiest of them all**"*, with **921 filed** `I-suggestion-causes-error` issues behind it. **And it makes *"I am certain this is wrong and uncertain how to fix it"* — the honest state for most interesting checks — inexpressible.**

**So: `verdict: violation · clean · unknown`, and separately `fix: Option<Fix>` carrying its own confidence** (rustc's `Applicability` is four-valued and machine-consumed: `rustfix` auto-applies only `MachineApplicable`).

⚠️ **`unknown` is a clean negative in the ecosystem — neither rustc nor clippy has it.** They collapse *undecidable* · *unactionable* · *not-applicable* to **silence**: *"code with macro expansions should just be ignored… It doesn't make sense to lint code that the coder can't change."*

⚠️ **But they can afford silence because `#[allow]` exists. purba cannot — so a check that silently skips what it cannot see is INVISIBLE UNDER-ENFORCEMENT: the user believes they are covered and is not.** Therefore **`unknown` is surfaced and counted as a coverage report, never confused with `clean`.** ⚠️ **This is the strongest argument for the position, and it is not the argument originally given for it.**

## 5. A project property is not a dial; per-check config is

⚠️ **Clippy ships 100 `clippy.toml` options covering 85 lints — and NINE are "…-in-tests" toggles** (`allow-expect-in-tests`, `allow-panic-in-tests`, `allow-dbg-in-tests`…). **For a test framework, *"different rules inside test code"* is not an edge case — it is the domain.**

**The distinguishing test: does it name a FACT about the project, or a CHECK the user dislikes?**

| | verdict |
|---|---|
| `rust-version = "1.96"` — MSRV gating, **one property consulted by ~120 call sites** | ✅ **a fact.** The check reads it and behaves correctly |
| `allow-panic-in-tests = true` | ⚠️ **a preference about one check — an `off` switch with a longer name** |

⚠️ **Named risk: this line is thinner than it sounds, and clippy's own nine test-toggles sit on the wrong side of it.** If purba needs different rules in test code, the honest form is **a fact the project declares once — *this directory is test code* — not a per-check opt-out.**

## ⚠️ What this costs, recorded rather than argued

**rustc built the hatchless level, wrote a rule against ever defaulting to it, and has never once used it — because the hatch is what buys the right to change the rules.** RFC 2476 says so directly: clippy may add and re-scope lints freely, without an RFC per lint, *"because at most you'll be forced to slap on an `#[allow()]` for your own crate following a Rust upgrade."*

⚠️ **purba refuses the hatch, so it must buy that right some other way. The five mechanisms above are the price: a blocking tier small enough to defend · a nursery-shaped category inside the same system · a demotion path faster than the repair path · surfaced `unknown` rather than silence · and project properties instead of per-check config.**

⚠️ **And oxitest's grounding fact was under-read: it had no per-site suppression AND no per-check config AND a global dial. Removing the dial is not removing one hatch of three — it is removing the only one there was.**

## Out of scope — carried to a future second map

**Which checks purba actually has**, and ⚠️ **whether contract checks and style checks have the same standing** — six of oxitest's eleven violations are style opinions (`BareAssert`, `BroadFixtureType`, `DictParametrize`, `ModuleLevelDef`, `MissingReturnAnnotation`, `SingleCaseParametrize`) against four contract checks and one undecidable. **That decides what purba imposes on every suite that adopts it, and it cannot be answered before those checks exist.**
