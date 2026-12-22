## Resolved

**purba checks what an undo put back, gives each case a temporary directory of its own, and watches the working tree. A failure names the case that wrote the change.** The person decided this on 2026-12-05, after [the research](https://github.com/kalonji-tools/purba/blob/833a5b44/research/shared-state.md#answer) (#1436), [the prototype](https://github.com/kalonji-tools/purba/issues/1437#issuecomment-7431417199) (#1437, all eight items hold) and [the blind rating](https://github.com/kalonji-tools/purba/issues/1438#issuecomment-7436457590) (#1438: the form scores 5.00 and 4.33 on the two new rows, pytest 4.00 and 3.00, oxitest 2.00 and 2.00).

```text
$ purba
✗ test_insert   test_db.py:12
    UsersDb was not restored
      'seed': b'1' != b'2'
    restore: stocks.py:30
⊘ test_count    UsersDb is changed since test_db.py:12
✗ test_seed     test_seed.py:4
    left ./users.db   took temp_db, users
✓ test_parse
```

The lines above are a sketch. The runner of #1437 does not print the second and the fourth line yet.

1. **The nine candidates [of the grilling](https://github.com/kalonji-tools/purba/issues/692#issuecomment-7427071869) are decided as written.** A `Checkpoints` stock must also subclass `Fingerprints`. A fingerprint after `restore` that differs from the one at the start fails the case, and the line names the case and `restore`. A later case that takes that stock is blocked. A `Samples` stock is not compared. Each case gets its own `TMPDIR`, and a directory that purba cannot remove fails its case. purba watches the whole tree under the working directory, names a file that a case left, and keeps it. The cases after a left file still run.
2. **A stock that was not restored shows its two fingerprints as a failed `==` shows two values.** The assertion design decides that layout. All three raters asked what changed, and only the fingerprint can say. `fingerprint` returns any object, and of the 13 fingerprints in [the prototype at `b003f0d2`](https://github.com/kalonji-tools/purba/tree/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form), 9 return a sha256 hash, 1 the bytes of a file, 2 a sorted list and 1 a dict. Only the dict can name the key `seed`. A hash shows as two strings of hex, and `FORM.md` can only advise a fingerprint that a person can read.
3. **The line of a left file lists the fixtures that the case took.** All three raters asked which fixture wrote the file. The list is a hint, not a proof. A walk of the tree around each fixture would name the writer, but it costs one walk for each fixture, and #1437 measured a walk at up to 387 ms on a built checkout.

Unmeasured: the memory that a fingerprint a person can read takes for each case. purba does not see a change to a server, or a write to a path outside the tree and outside `TMPDIR`. The walk of the whole tree is strict on purpose, and a later issue may relax it.

The records of fixtures are rewritten under the map #1435.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
