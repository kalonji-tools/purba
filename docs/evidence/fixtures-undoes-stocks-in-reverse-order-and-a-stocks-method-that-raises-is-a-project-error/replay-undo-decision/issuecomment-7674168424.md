## Resolved

**Yes. A replay builds each stock again, and fixtures undoes each stock before the replay ends. purba takes the fingerprint after the replay's `restore`, and a breach names the case of the replay.** The person decided this on 2026-12-13, in two rounds on this issue.

1. **A replay builds each stock again.** A replay is a fork of the zygote, so the values of the test's process are gone. It opens and marks each `Checkpoints` stock, samples each `Samples` stock, and runs the act of the test again.
2. **Fixtures undoes each stock before the replay ends by `_exit`.** Before that `_exit`, fixtures restores each `Checkpoints` stock and discards each `Samples` stock. The `with` exit and the `finally` of the test still do not run in a replay.
3. **purba takes the fingerprint of a `Checkpoints` stock as the replay opens it, and again after its `restore`.** Two that differ are `stock-left-changed` of the case, which keeps its outcome. The line names the case and the expectation that the replay read. purba blocks each later case that takes the stock.
4. **A case whose own undo left a stock changed gets no replay.** Its breach is an error of the case, and purba asks for no replay of a case with an error.
5. **The temporary directory and the walk of the tree of a replay are a question of their own:** [Does a replay get a temporary directory of its own, and does purba walk the tree after the last replay?](https://github.com/kalonji-tools/purba/issues/1504)
6. **What a `restore` or a `discard` that raises gives is a question of its own,** for a case and a replay alike: [What does purba do when the restore or discard of a stock raises?](https://github.com/kalonji-tools/purba/issues/1505)
7. **One record holds what a replay undoes and checks.** [Write the record of what a replay undoes and checks before it ends](https://github.com/kalonji-tools/purba/issues/1506) waits on item 5's issue.

| fact that the person weighed | source |
|---|---|
| a replay is a process that the zygote forks to run a test again, and to read one expectation alone | [`CONTEXT.md` L313](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md?plain=1#L313), [each test runs in a process of its own, L42](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L42) |
| a fork for a later expectation forks from the test's process at its first expectation, so it does not run the act again | [the same, L41](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L41) |
| a replay ends at its reading: `REPLAYS` sends the verdict and ends the process by `_exit`, which runs no `with` exit and no `finally` | [`lib.rs` L421-L424](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/lib.rs#L421-L424), [`zygote.rs` L1074-L1090](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L1074-L1090), [L731-L735](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L731-L735) |
| purba asks for no replay of a case that has an error | [`order.rs` L151-L158](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/order.rs#L151-L158) |
| each breach after a case names that case, and not a later case; purba takes a fingerprint as the case opens a `Checkpoints` stock, after `restore`, and before and after each reading | [the record of a stock's undo, L38](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L38), [L85](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L85), [L89](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L89) |
| with the test's `with conn:` still open, a `restore` from a second connection of `sqlite3` raised `OperationalError('database is locked')` when its timeout ran out; after the `with` exit, the same `restore` left 0 rows | the probe, below |
| `main` has no code of a stock, of a temporary directory for each case, or of the walk of the tree | `git grep -i -E "stock\|checkpoint\|fingerprint\|Samples" 74bd5cb6 -- crates python` finds nothing |

The options that the person rejected:

- **The replay unwinds the test, then undoes each stock.** The undo would come in the order of the case, after the `with` exit, which releases a lock first. It needs a new way to end a replay, and rewrites [L42](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L42).
- **No replay for a test that takes a stock.** The act would run once. For such a test, nothing would check that a reading changes no later reading.
- **purba trusts the replay's undo.** A later case that reads the change fails, and its line names the later case and not the case that changed the stock, against [L38](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L38).
- **A case whose undo left a stock changed still gets its replays.** The replay would open the changed stock, so its reading could differ from the reading in order, and give a second project error that the `restore` caused.

The costs that the person accepted, for the record's Downside:

- **A replay undoes each stock before the `with` exit of the test.** A `with` that holds the stock at a later expectation can make `restore` wait and raise, as the probe shows. `sqlite3` waits 5 s by default. [What does purba do when the restore or discard of a stock raises?](https://github.com/kalonji-tools/purba/issues/1505) decides what purba does then.
- **Each replay runs the act on the stock again,** and adds an open, a mark, a `restore` and their fingerprints.
- **A case whose undo left a stock changed reads its later expectations in order only.**
- **The line of a breach in a replay is a sketch.** No blind rating scored it. The design in depth of assertion decides its layout, as [L86](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L86) says of each breach of a stock.

Not checked:

- How many tests of the 9 pinned suites have a thread alive at the first expectation and take a stock. No suite names a stock yet.
- A database other than SQLite, and macOS: the probe ran `sqlite3` on Linux.

<details>
<summary>The probe</summary>

CPython 3.13.13 on Linux, `python -I locked_restore.py`. The probe sets a timeout of 0.5 s; the default is 5 s.

```text
reading inside the with body: count = 1
A: restore under the open transaction raised after 0.50 s: OperationalError('database is locked')
B: restore after the `with` exit: OK, rows left = 0
3.13.13
```

```python
"""Probe: a replay that ends inside a test's `with conn:` body, then restores the stock.

The test's connection holds an open write transaction (no `with` exit ran).
The fixture's restore opens a second connection, as a fixture would, and writes.
"""
import pathlib
import sqlite3
import sys
import tempfile
import time

db = pathlib.Path(tempfile.mkdtemp()) / "users.db"
setup = sqlite3.connect(db)
setup.execute("create table users (name text)")
setup.commit()
setup.close()

# the replay runs the test's act, inside `with conn:`, and stops at its reading
conn = sqlite3.connect(db)
conn.__enter__()
conn.execute("insert into users values ('ann')")
reading = conn.execute("select count(*) from users").fetchone()[0]
print(f"reading inside the with body: count = {reading}")

# order A: undo before the `_exit`, the `with` exit never ran
restore = sqlite3.connect(db, timeout=0.5)
start = time.monotonic()
try:
    restore.execute("delete from users")
    restore.commit()
    print("A: restore under the open transaction: OK")
except sqlite3.OperationalError as err:
    print(f"A: restore under the open transaction raised after {time.monotonic() - start:.2f} s: {err!r}")

# order B: unwind first, so the `with` exit runs (with an exception: rollback), then undo
conn.__exit__(BaseException, BaseException(), None)
try:
    restore.execute("delete from users")
    restore.commit()
    left = restore.execute("select count(*) from users").fetchone()[0]
    print(f"B: restore after the `with` exit: OK, rows left = {left}")
except sqlite3.OperationalError as err:
    print(f"B: restore after the `with` exit raised: {err!r}")
print(sys.version.split()[0])
```

</details>

Assisted-by: Claude:claude-opus-5-5
