## Resolved

On "what the line tells", B, which carries the fixes, scored above A on each seed and for each rater but one, who scored both 4 on seed 3 ([findings](https://github.com/kalonji-tools/purba/issues/1855#issuecomment-8120680030)): 4.67 beside 3.33 for `purba --cases-at-once 0`, and 4.33 beside 3.67 for `cases-at-once = "auto"`. On seed 2, B's fix covers both readings of 0, and it does not say that 1 is the default, because a project's file can set the count. On seed 3, `purba has no "auto"` stops a tester from trying another spelling. No line says why 4. The lines are written, not run. Nothing is built.

The person decides. [How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804) now picks the words of each line.
