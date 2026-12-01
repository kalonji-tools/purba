# Known items of b1346 (spec 7291038603, agreed 2026-11-30T20:59Z), judged on the diff 5b865184..head
G1 mise run check exits 0. G2 mise run lint exits 0. G3 mise run test exits 0.
1. load.rs L665: "a wait in the test" becomes "a wait in the test or its module"; nothing else in the line changes.
2. kinds.bats: the case at L379 takes the new words.
3. kinds.bats: a new case after it puts the hook in the module, with three expectations, and compares the whole line.
4. The record's L71 second and third sentences become the spec's four sentences (module, library hook, replay).
5. A fact row goes at the end of the record's table, with the scores 3.00, 4.00, 4.67 and the person's pick.
6. Forms A and B go in no Considered Options; zygote.rs L137 and L676, row 7, the figure and L120 do not change.
7. TDD: the test cases are committed before the change of load.rs and the record.
