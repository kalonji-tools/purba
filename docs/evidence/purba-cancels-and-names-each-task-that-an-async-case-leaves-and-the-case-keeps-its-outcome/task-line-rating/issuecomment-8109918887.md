## Resolved

On "what the line tells", the words that name the line that started the task scored one point above the words that name the coroutine, on each seed and for each rater: 4.67 beside 3.67 for a task that a test leaves pending, 5.00 beside 4.00 for a task that raised, and 4.00 beside 3.00 for the task of a backend that a fixture never closed ([findings](https://github.com/kalonji-tools/purba/issues/1845#issuecomment-8109910781)). On that last seed, the words of the coroutine named a line inside cashews. pytest scored 1.00 on each seed, and oxitest at most 3.00.

Neither version names the fixture or says what to change.

A task that the test leaves can end during the undo of a stock, and then no line names it.

The person decides. [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693) now picks the words of its lines.
