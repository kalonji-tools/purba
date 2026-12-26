## Resolved

Yes. The nine candidates of [On which loop and in which task does purba run an async test and an async fixture?](https://github.com/kalonji-tools/purba/issues/1781) hold together, beside the workers and the time limit ([findings](https://github.com/kalonji-tools/purba/issues/1828#issuecomment-8091961489)).

One breaks in a replay. A replay ends inside the test, so it cannot await the async undo of a stock. [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) removes the cause: a judgement, unbuilt.

Nothing is built. The grilling now decides each candidate.
