# The type of an issue ranks it in its map: a research, then a prototype or a grilling, then a task

## Context and Problem Statement

No rule of purba ranks the open issues of a map, so the next one can be any of them.
A task can then start while a question that decides it is still open.

| fact | source |
|---|---|
| each issue of a map carries one of four types in a `wayfinder:` label | [`SKILL.md` L65 at `fe3b143d`](https://github.com/mattpocock/skills/blob/fe3b143d813e0d9f0b22531e4e4c5f239745d643/skills/engineering/wayfinder/SKILL.md?plain=1#L65) |
| a task is the one type that does work, and the other three decide | [`SKILL.md` L80 at `fe3b143d`](https://github.com/mattpocock/skills/blob/fe3b143d813e0d9f0b22531e4e4c5f239745d643/skills/engineering/wayfinder/SKILL.md?plain=1#L80) |
| when nobody names an issue, the wayfinder skill takes the first issue that no open issue blocks and nobody holds, in the order of the map | [`SKILL.md` L69 at `fe3b143d`](https://github.com/mattpocock/skills/blob/fe3b143d813e0d9f0b22531e4e4c5f239745d643/skills/engineering/wayfinder/SKILL.md?plain=1#L69), [L123](https://github.com/mattpocock/skills/blob/fe3b143d813e0d9f0b22531e4e4c5f239745d643/skills/engineering/wayfinder/SKILL.md?plain=1#L123) |
| no line of `AGENTS.md` and no record on `main` names the next issue of a map, its frontier or its order | `git grep -n -i -E -e 'next issue' -e frontier -e 'order of the map' c1792f58 -- AGENTS.md docs/decisions` finds nothing |

## Considered Options

- **The order of the map alone, as the wayfinder skill takes it.** A task can then start before the question that decides it.
- **The context picks between a prototype and a grilling.** Nothing names what in the context picks, so each pick is a judgement. The order of the map already places the two.

## Decision Outcome

**Reach:** [issue](../../CONTEXT.md#issue) `/AGENTS.md`

**Area:** workflow

**The type of an issue ranks it in its map: a research, then a prototype or a grilling, then a task.**
The order holds only when nobody names the next issue.
A task then starts only after each question that decides it has an answer.

- **A prototype and a grilling share one rank.** The order of the map puts one before the other.
- **The order of the map breaks a tie inside a rank.**
- **The type of an issue is its `wayfinder:` label.**

**Downside:**

- **A map cannot put a task first by its order alone.** A task goes first only when somebody names it, or when it blocks each issue that must wait for it.

## Confirmation

No command checks which issue of a map starts next, so a reviewer judges it.

[Which issue of a map does a session take next, when nobody names one?](https://github.com/kalonji-tools/purba/issues/1800) decided the order, the rank of a prototype and a grilling, and the tie.
