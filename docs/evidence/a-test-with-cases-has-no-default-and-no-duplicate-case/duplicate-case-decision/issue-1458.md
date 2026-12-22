## Question

**Does purba refuse two cases of one test that give the same inputs?**

```python
two       = case(test_count, expected=2, library=use(stocked))
two_again = case(test_count, expected=2, library=use(stocked))
```

## Facts

- In the grilling of [defaults with cases](https://github.com/kalonji-tools/purba/issues/1451), the person said: "as a tester I don't want hidden and/or duplicate tests."
- The 1015 runner checks each case alone ([`refuse_case`, run.py L911 at `e39e6e01`](https://github.com/kalonji-tools/purba/blob/e39e6e01/prototypes/1015-form/run.py#L911)), so it runs both cases above.
- Where a test keeps a default, a case that leaves the input out matches a case that names the default: `case(test_count, expected=2)` and `two_again` above. [The candidates of defaults with cases](https://github.com/kalonji-tools/purba/issues/1451) refuse a default on a test with cases, so two such cases would read the same.
- Python cannot tell whether two values such as `object()` or two lambdas are the same. The port of loguru gives a lambda as an input ([`format_e`, L73 at `e39e6e01`](https://github.com/kalonji-tools/purba/blob/e39e6e01/prototypes/1015-form/benchmark/loguru-format/form/test_add_option_format.py#L73)).
- Selection parses each module, and can see each `case(…)` with no import ([the prototype, item 7](https://github.com/kalonji-tools/purba/issues/1456#issuecomment-7623056526)).

## Decide

1. Whether purba refuses two cases of one test that give the same inputs.
2. If it does, what "the same" means for a value that Python cannot compare, which part refuses, and what its line says.

Assisted-by: Claude:claude-opus-5-5
