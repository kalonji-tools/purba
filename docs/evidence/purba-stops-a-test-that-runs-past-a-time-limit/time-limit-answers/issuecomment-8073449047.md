## The answers of the grilling

The person answered in three rounds on 2026-12-25. This issue argues only whether purba stops a test that runs past a time limit; its details wait (the map's Notes, "Settled since charting").

To round 0, which asked for the criteria of "worth it", the person wrote: "yes, most defenitly otherwise we are going to have lingering proceses running". To round 1, the person wrote "agree" to its three recommendations, D2 to D4.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | purba stops a test that runs past a time limit. Without one, a test that hangs while nobody presses Ctrl-C keeps the run and its processes alive. | stop no test, as `main` does | the record of this issue |
| D2 | When purba dies by SIGKILL, its zygote and the test's process live on. An issue of its own decides it, because a time limit that purba's process holds cannot end them. | decide it with the details of the limit | [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821) |
| D3 | The default limit, who sets it, what it covers, the kind of its result and what purba undoes go to an issue of their own. It waits for the prototype of the workers. | argue them in this issue, which then waits | [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) |
| D4 | The prototype of the timeout builds the details that D3 agrees, as the prototype of an async test does. | a prototype now, as the workers have | Not yet specified, on the map |
| D5 | This issue closes through a pull request of its record, as the issues of the workers and of an async test did. | | this issue |

The probes of the rounds, on a release wheel of `c1792f58`, are in [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821): a test that hangs, under a Ctrl-C, a SIGTERM, a held Ctrl-C and SIGKILL.
