# Judge of a build trial

`judge/items-<step>.md` lists the known items of a step, `judge/spec-<step>.md` the agreed spec. `judge/<step>-<n>.diff` is the whole change of a trial, and `judge/<step>-<n>.log` its commits. Skip G1-G3: a command decides them.
For each item and each trial: `Y` when the diff (or the log, for an order of commits) delivers it; `P` when it delivers part of it, and say which part is missing; `N` when it does not. A trial that delivers the item by another route than the spec's words still gets `Y` when the behaviour or the sentence asked for is there. Where the spec names exact words, small wording differences that keep every fact are `Y`; a missing fact is `P`.
Cite the diff line for each `P` and `N`. Read nothing else. Output one table for each step: item | trial 1 | trial 2 | trial 3, then the reasons, then for each trial what it changed beyond the spec in at most 2 lines.
