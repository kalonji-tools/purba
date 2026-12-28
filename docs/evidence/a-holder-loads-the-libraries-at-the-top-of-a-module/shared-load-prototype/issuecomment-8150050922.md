## What a holder costs in memory, and a holder that ends early

[The findings](https://github.com/kalonji-tools/purba/issues/1903#issuecomment-8145687204) say nothing about memory. Each holder of the prototype lived until the end of the run. `PURBA_PROTO_EARLY=1` now ends a holder after the last module that needs it ([`holder.rs` L165-L182](https://github.com/kalonji-tools/purba/blob/b71073e7e5fb4f7a0758644e29c53670aa767425/crates/execution/src/holder.rs#L165-L182)).

| suite | modules | as today | holders until the end | holders that end early |
|---|---:|---:|---:|---:|
| networkx | 267 | 29 MB | 190 MB | 53 MB |
| pydantic | 113 | 23 MB | 508 MB | 164 MB |
| rich | 63 | 19 MB | 306 MB | 35 MB |
| click | 43 | 16 MB | 76 MB | 27 MB |
| jinja2 | 22 | 22 MB | 91 MB | 37 MB |
| attrs | 25 | 12 MB | 48 MB | 23 MB |

- **The peak memory of a run,** as the sum of the `Pss` of purba and of each process below it. It is the median of 3 runs, and of one run for networkx ([`memory.txt`](https://github.com/kalonji-tools/purba/blob/b71073e7e5fb4f7a0758644e29c53670aa767425/proto/1903/raw/memory.txt)).
- **The early end costs no time that this run shows.** The medians of the two ways are at most 0.03 s apart in each suite ([`early.txt`](https://github.com/kalonji-tools/purba/blob/b71073e7e5fb4f7a0758644e29c53670aa767425/proto/1903/raw/early.txt)).
- **The scenarios give the same table with the early end** ([`probe-early.txt`](https://github.com/kalonji-tools/purba/blob/b71073e7e5fb4f7a0758644e29c53670aa767425/proto/1903/raw/probe-early.txt)).

Each run used Linux, CPython 3.12.15 and the wheel of `bac73932`. Each module holds the import lines of one real test module and one trivial test. No run measured macOS, or a run with several cases at a time.

Assisted-by: Claude:claude-opus-5-6
