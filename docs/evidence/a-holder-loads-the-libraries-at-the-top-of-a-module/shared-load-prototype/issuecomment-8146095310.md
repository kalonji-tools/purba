## Correction: the times of the suites, and one more way to share

**The seconds in [the findings](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8145687204) are about twice too high.** Other work slowed the machine during that run. I timed each suite again on a quieter machine. The table replaces the one there. The range of 23% to 85% becomes 24% to 83%.

| suite | modules | today | own imports | first imports | leading libraries | leading libraries, always in a holder | share all |
|---|---:|---:|---:|---:|---:|---:|---:|
| networkx | 267 | 21.6 s | 3.0 s | 6.6 s | 3.6 s | 4.0 s | 2.9 s |
| pydantic | 113 | 5.1 s | 2.7 s | 4.7 s | 2.8 s | 3.0 s | 1.2 s |
| rich | 63 | 2.4 s | 1.4 s | 2.0 s | 1.8 s | 2.2 s | 0.9 s |
| click | 43 | 1.6 s | 0.9 s | 1.3 s | 0.9 s | 1.0 s | 0.4 s |
| jinja2 | 22 | 1.8 s | 1.0 s | 1.3 s | 0.8 s | 0.8 s | 0.6 s |
| attrs | 25 | 1.0 s | 0.5 s | 0.8 s | 0.5 s | 0.5 s | 0.4 s |

The first two rows are medians of 3 runs ([`suites-large.txt`](https://github.com/kalonji-tools/purba/blob/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903/raw/suites-large.txt)), and the others of 5 runs that alternate the ways ([`suites-small.txt`](https://github.com/kalonji-tools/purba/blob/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903/raw/suites-small.txt)).

**A test can read something else alone than beside another module.** The findings do not say so. "Share the leading libraries" uses a holder only when a second module imports the library. So a library that keeps its pid, reads its importer or counts `sys.modules` stores one thing when `test_1.py` runs alone, and another when `test_2.py` runs too ([`alone.txt`](https://github.com/kalonji-tools/purba/blob/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903/raw/alone.txt)). [No outcome depends on the cases that ran beside the test, L18](https://github.com/kalonji-tools/purba/blob/1652588e/LANDSCAPE.md?plain=1#L18).

**A holder for each module, also a lone one, takes that difference away.** The test then reads the same alone and beside another module. The 29 scenarios give the same table as "leading libraries" ([`probe-always.txt`](https://github.com/kalonji-tools/purba/blob/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903/raw/probe-always.txt)). One module that imports networkx takes a median of 101 ms, and 98 ms today ([`one-module.txt`](https://github.com/kalonji-tools/purba/blob/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903/raw/one-module.txt)). A library that the holder refuses loads twice, once there and once in the module.

The prototype is now at [`b6cf4583`](https://github.com/kalonji-tools/purba/tree/b6cf45839f47f269b1649008897b012610a1c09a/proto/1903).

Assisted-by: Claude:claude-opus-5-6
