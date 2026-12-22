## What

[The record of a suppression, L48](https://github.com/kalonji-tools/purba/blob/10a428fc/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48) says that a test's suppression sits "on its own line directly above the `def` or above its first decorator". For a test with a decorator, the line directly above the `def` lies between the decorator and the `def`. `main` refuses a suppression there.

On `main`, a test starts at its first decorator ([`purba_comment.rs` L659-L668](https://github.com/kalonji-tools/purba/blob/10a428fc/crates/selection/src/purba_comment.rs#L659-L668)), and a comment reaches a test only directly above that start ([L387-L391](https://github.com/kalonji-tools/purba/blob/10a428fc/crates/selection/src/purba_comment.rs#L387-L391)). A suppression between the decorator and the `def` is a fault of the module, `line <n> suppresses above no test` ([L444](https://github.com/kalonji-tools/purba/blob/10a428fc/crates/selection/src/purba_comment.rs#L444)), which blocks each test of the module ([L63](https://github.com/kalonji-tools/purba/blob/10a428fc/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L63)). No test of `main` puts a suppression there.

The probe: this test, appended to `crates/selection/tests/select.rs` in a clone at `10a428fc`, run with `cargo test -q -p purba-selection --test select probe_a_suppression -- --nocapture` and `LD_LIBRARY_PATH` set as `test:rust` sets it.

```rust
#[test]
fn probe_a_suppression_between_a_decorator_and_its_def() {
    let between = concat!(
        "import functools\n\n\n",
        "@functools.cache\n",
        "# purba: suppress[foreign-decorator] the probe\n",
        "def test_x():\n",
        "    assert 1 == 1\n",
    );
    let above = concat!(
        "import functools\n\n\n",
        "# purba: suppress[foreign-decorator] the probe\n",
        "@functools.cache\n",
        "def test_x():\n",
        "    assert 1 == 1\n",
    );
    eprintln!("PROBE fault, between: {:?}", module_fault("test_between.py", between));
    eprintln!("PROBE judged, between: {:?}", judged("test_between.py", between));
    eprintln!("PROBE fault, above: {:?}", module_fault("test_above.py", above));
    eprintln!("PROBE judged, above: {:?}", judged("test_above.py", above));
}
```

```
PROBE fault, between: Some("line 5 suppresses above no test")
PROBE judged, between: ([], ["test_m.py::test_x [foreign-decorator] the decorator functools.cache is not purba's, and purba cannot see what it does"])
PROBE fault, above: None
PROBE judged, above: (["test_m.py::test_x"], [])
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 88 filtered out; finished in 0.00s
```

Testers follow the words. In [the rating of the words that say where a suppression goes](https://github.com/kalonji-tools/purba/issues/1543#issuecomment-7701774604), the rules of the form held the words of L48, and a rater read them as allowing the site between the decorator and the `def` ([rater 3](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/rater3_scores.md)). `foreign-decorator` sits in the practice tier ([L54](https://github.com/kalonji-tools/purba/blob/10a428fc/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54)), and each test that it refuses carries a decorator.

## Done when

- The record of a suppression and `main` agree on where a test's suppression sits.
- The person agreed to the change.

Assisted-by: Claude:claude-opus-5-5
