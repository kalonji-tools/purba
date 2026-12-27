## Resolved

On "what the line tells", the words that say a task of the test was pending when the test returned scored one point above the words as rated, "at the end of the case", on each seed whose line they change and for each rater: 5.00 beside 4.00 for a task that writes after 50 ms, and 4.67 beside 3.67 for a task of `cache.set` ([findings](https://github.com/kalonji-tools/purba/issues/1848#issuecomment-8116862341)). On the task of a fixture, where both print the same line, both scored 4.00. pytest scored 1.00 on each seed, and oxitest at most 2.00.

Under pytest and oxitest, the write of the task of `cache.set` lands during or after the undo of the fixture. purba cancels it as the test returns, before it runs.

The person decides. [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693) now picks the words of the line of its first check.
