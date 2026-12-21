# Port notes: test_extraneous_numerical_content

## Where the port differs

1. **Top-level function, no `self`.** TESTS.md "A test": purba does not call a method of a class.
2. **`@pytest.mark.xfail(strict=True)` became `# purba: known_failure[dateutil #1029: parser interprets price and percentage as parts of the date]`.** SWITCHES.md "Mark a known failure". The reason is the original's issue ref and comment. purba's mark is strict, like the original.
3. **`expected = datetime(2000, 4, 20)` / `assert res == expected` became `assert res.isoformat() == "2000-04-20T00:00:00"`.** TESTS.md "An expectation": the expected value is a literal. For a naive datetime this checks the same thing: the date, the time, the microseconds, and no tzinfo.

## Rules that are wrong or unclear

- **Wrong: "A name bound to a literal also works."** Each of these was refused:
  - `expected = "2000-04-20T00:00:00"` then `assert res.isoformat() == expected` gave `project error: [computed-expected] line 21 computes expected, and an expected value is a literal`.
  - `res = "x"; expected = "x"; assert res == expected` gave the same error.
  - A module constant `EXPECTED = "..."` gave `line 8 computes EXPECTED`.

  Only an inline literal passed. A literal on the left (`assert "x" == res`) also passed.
- **Unclear: is a constructor call such as `datetime(2000, 4, 20)` a literal?** It is not: `line 20 computes expected`. The rule does not say how to check a value that has no literal form. I had to choose a text form (`isoformat()`) myself.

## What surprised me

- A known failure line prints only the reason. It does not show the value that was read (`2014-04-25T20:00:00`), but a failed case does show it. So I could not see from the run *how* the bug shows.
- After a blocked run, `.purba/` stays in `port/`, empty, though the rerun line named `.purba/failed.q`.
