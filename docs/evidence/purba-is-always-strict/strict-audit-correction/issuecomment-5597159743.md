## ⚠️ CORRECTION — strict mode was refused on a bad argument. It is not refused.

The resolution above lists **strict mode** under *"Refused, with the evidence"*, reading: *"neutralised — pytest shipped `strict` in 9.0 on 2025-11-05. Validated as a need, dead as a differentiator; and `oxitest#2205` found 7 of 11 of oxitest's own strict mechanisms defective."*

⚠️ **Both halves of that are wrong as reasons to refuse.**

**1. "Pytest now does it too" is an argument about differentiation, not about need.** [#25](https://github.com/kalonji-tools/purba/issues/25) reported strict as **validated *and* neutralised** — validated because the incumbent adopting a feature is evidence the need is real. Only the first half belongs in a feature decision. ⚠️ **A successor does not drop a feature because the incumbent caught up; that reasoning would delete the fixture model too**, which pytest also has.

**2. "7 of 11 mechanisms defective" is evidence about detectors, not about the mode.** `oxitest#2205`'s own rule is *a detector good enough to suggest is not thereby good enough to gate* — which says **fix or drop the detector**, never *drop the mode it serves*. A finding about checks was used as evidence against the premise those checks existed to serve.

## The decision, corrected

⚠️ **Strict is a founding premise of oxitest and it carries to purba — but NOT as a dial. purba is always strict. Strict is the de facto and only mode.** There is no `--strict=abort|enforce|off`, and no off switch.

**The reasoning for removing the dial rather than porting it:** ⚠️ **if strict is the premise, a dial that turns it off is precisely the decay path**, with a flag on it. oxitest shipped three modes and `oxitest#2205` then found seven of eleven mechanisms defective — a dial makes a broken check survivable, which is why it survives.

⚠️ **And always-on RAISES `#2205`'s bar rather than lowering it: with no escape hatch, every strict check must be decidable, because there is nowhere to escape to. A check that cannot decide cannot exist at all.** That makes the position self-enforcing instead of aspirational.

## What this changes elsewhere

- **The skeleton is unaffected as a list** — strict is not an eighth-and-a-half item; it is a **property of the whole**, closer to a working rule than a feature.
- ⚠️ **It does not await a candidate.** A premise is not candidate-justified. This is a third instance of the same carve-out, alongside the query language and (on [#18](https://github.com/kalonji-tools/purba/issues/18)) the coverage mark.
- ⚠️ **The open question is which checks can exist under always-on**, and that is substantial rather than a detail — `#2205` killed seven of eleven under a *weaker* rule than this one. Spun out to [What does always-strict mean, and which checks can exist under it?](https://github.com/kalonji-tools/purba/issues/32).
- **[#18](https://github.com/kalonji-tools/purba/issues/18)'s question 3 is restored to a live question** rather than a corrected premise: it asks what a hole does under strict, and strict now exists.
