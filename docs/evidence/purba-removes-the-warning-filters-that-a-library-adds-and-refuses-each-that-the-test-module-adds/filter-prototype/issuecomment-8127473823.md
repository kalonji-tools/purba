## Findings

The prototype holds, with one change to the first candidate: purba puts the filters back **as the import ends**, and not only after a statement. The branch is [`proto/1864-warning-filters`](https://github.com/kalonji-tools/purba/tree/c8d306f8/proto/1864) at `c8d306f8`. The wheel comes from its commit `f55065d2`. Nothing on `main` changed.

| mode | when the filters go back |
|---|---|
| `main` | never; a filter that stays refuses |
| `step` (the candidate of this issue) | after the load, the build of the inputs, each statement, the entry of a `with`, and each reading |
| `import` | the same, and also as the outermost import ends |

Both `step` and `import` refuse a filter that the test module's own code adds by a function of `warnings`. At `c8d306f8` they pass one that it adds by a change to the list `warnings.filters`. The section on one statement says what closes that.

### 1. The outcomes and the lines

Each scenario gives the same lines on CPython 3.12.14, 3.13.13, 3.14.4 and 3.14.10 free-threaded. On 3.12.14, the mode `main` gives the same lines as a wheel of `f6947c74`, before the prototype ([the control](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/control-main-312.txt)).

| scenario | `main` | `step` | `import` |
|---|---|---|---|
| numpy at the top, in the body, or in the code under test | blocked | passed | passed |
| the act warns after it imports scipy, in one statement | blocked by the filter | passed, and no line names the warning ([L48](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L48)) | `[unexpected-warning]` ([L54](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L54)) |
| a reading does the same | passed, and no line names the warning | the same ([L50](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L50)) | `[unexpected-warning]` ([L56](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L56)) |
| a `warns` holds the import and the warning | blocked by the filter | failed: "the statement did not warn it" ([L135](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L135)) | passed ([L140](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L140)) |
| a library hides a warning for a block of its own, and imports inside it | passed | passed | passed |
| a helper beside the test, or a library that edits the list, hides every warning | blocked by the filter | `[unexpected-warning]` | `[unexpected-warning]` |

`main` lets the test module's own filter hide a warning in five kinds of place: at its top inside `catch_warnings`, in a helper that puts it back, in a reading, in a fixture and in the undo of a stock ([L77-L123](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L77-L123)). This issue named two. Both modes refuse each of them, and the line names the line that added the filter.

A library's filter in a fixture passes on `main` too, because execution holds the filters only after the build ([L119](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L119)).

### 2. Inside a reading

Yes, in `import`. The object that takes the place of `_find_and_load` copies the filters before the outermost import, and writes them back as that import ends, also when it raises. An import on a second thread holds too.

One case escapes: a module that `importlib.util.LazyLoader` loads never goes through `_find_and_load`. When it loads and warns inside one statement, its warning stays hidden ([L213](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L213)). `main` refuses that act.

### 3. A fork and a replay

A later expectation gives the same verdict by a fork and by a replay, for the test's own filter and for scipy's ([L196-L200](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/scenarios-312.txt#L196-L200)).

### 4. Which hidden warnings show

- **A usual call of 11 libraries gives none.** numpy, pandas, scikit-learn, scipy, requests, boto3, bleach, litellm, sympy, deepdiff and langchain-core: `main` blocks 11 of 11, and `import` passes 11 of 11 ([`noise-312.txt`](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/noise-312.txt#L35-L47)).
- **Six of the 10 filters hide a warning that a call gives after the import** ([L25-L33](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/noise-312.txt#L25-L33)). litellm's three hide warnings about pydantic code of the test itself: a field in a protected namespace, `model_fields` on an instance, and a `ReadOnly` item. The others are scipy's for `np.matrix`, requests's for a second import of `urllib3.contrib.socks`, and bleach's for a private class of its own.
- **I found no call for the other four.** No extension module of these libraries holds the text of numpy's three, and no code of urllib3 or botocore gives the warning of botocore's one.

### 5. The cost

None that the runs show. 960 trivial tests, six rounds with the modes in turn, on 3.12.14 ([`cost-312.txt`](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/cost-312.txt)):

| mode | median | range |
|---|---|---|
| `main` | 11.30 s | 11.28 s to 12.71 s |
| `step` | 11.63 s | 11.25 s to 12.17 s |
| `import` | 11.53 s | 11.24 s to 11.71 s |

### purba's own tests

Under `import`, 555 of 557 wheel tests pass. The other two still refuse, and their line names the line that added the filter, where `main` names the module or the `with` ([L319 and L586](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/suite-wheel-import.txt#L319)). Three of the 555 fail under `bats --jobs`, in `main` too, and pass without it ([`suite-wheel-serial.txt`](https://github.com/kalonji-tools/purba/blob/c8d306f8/proto/1864/raw/suite-wheel-serial.txt)). The Rust tests pass.

### One statement that adds a filter and warns

These runs came after the answer. They are at [`27fc7e17`](https://github.com/kalonji-tools/purba/tree/27fc7e17/proto/1864), whose wheel comes from its commit `05dd64bb`. That commit refuses a list that code edits by hand: at a boundary the filters differ, and no function of `warnings` ran. The four CPythons again give the same lines, and the mode `main` still gives the lines of a wheel of `f6947c74`.

| scenario | `main` | `import` at `c8d306f8` ([its runs](https://github.com/kalonji-tools/purba/blob/6d04e38a/proto/1864/raw/one-statement-before-312.txt)) | `import` at `27fc7e17` |
|---|---|---|---|
| the test module edits `warnings.filters` and warns, in the act | refused ([L7](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L7)) | passed, and no line names the warning | refused ([L25](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L25)) |
| the same in a reading | passed ([L8](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L8)) | passed | refused ([L26](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L26)) |
| a library's function adds a filter and warns, in the act | refused ([L3](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L3)) | passed | passed ([L21](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L21)) |
| the same in a reading | passed ([L4](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L4)) | passed | passed ([L22](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L22)) |
| a library's function hides its own warning by its own `with`, in the act | passed ([L5](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L5)) | passed | passed ([L23](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L23)) |

purba cannot tell who edited the list, so a library's function that edits it by hand is refused too, as on `main` ([L28](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L28)). An edit as a library loads goes back ([L213](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L213)).

At `27fc7e17`, a filter at the top of the test module gives the words of `main` ([L112](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/scenarios-312.txt#L112)). So 556 of 557 wheel tests pass under `import`, and the other one names the line of the filter where `main` names the line of the `with` ([L576-L586](https://github.com/kalonji-tools/purba/blob/27fc7e17/proto/1864/raw/suite-wheel-import.txt#L576-L586)).

### Not measured

- macOS.
- The time that the import of a large library takes with the object in place.
- Two threads that import at one time, each with a filter of its own.