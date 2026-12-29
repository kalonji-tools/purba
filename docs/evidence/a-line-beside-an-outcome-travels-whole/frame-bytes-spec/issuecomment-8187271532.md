## Spec, read against `main` at `e197d628`

serde derives how each `Message` of `frame.rs` is written and read, and `postcard` writes the bytes.
In a trial on a clone of `e197d628`, `frame.rs` goes from 546 lines of code to 99. On it, `test:rust`, `lint:rust`, `lint:crates`, `lint:licences`, `lint:manifests` and `lint:wiring` pass, and so do the 698 tests under `tests/` on its wheel.

The architect agreed to `postcard`, to both scores and to its trust on 2026-12-29, in the terminal session with the agent. The tracker does not record it, so no link decides it (unmeasured). An earlier text of this comment picked `serde_json`, and the architect answered: "I prefer not to use json for this section of the system".

### The crate

I measured each crate on 2026-12-29 with `mise run list:needs --shortlisted`, on a clone where each entry had that day as `measured`.

| crate | blast area | upkeep | maintainers | review | tests | `unsafe` | churn | owner | pain | relief | verdict |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|---|
| **`postcard` 1.2.0**, with `alloc` alone | 1 | 1 | 3 | 3 | 2 | 2 | 1 | 3 | 1.57 | 2 | joins, and is the pick |
| `rmp-serde` 1.3.1 | 1 | 2 | 2 | 3 | 2 | 1 | 1 | 3 | 1.50 | 2 | would join |
| `serde_json` 1.0.157 | 1 | 1 | 1 | 3 | 1 | 3 | 1 | 3 | 1.43 | 2 | would join |

- **[The shortlist](https://github.com/kalonji-tools/purba/blob/e197d628/.config/shortlists.toml?plain=1#L344-L356) says that `postcard` needs relief 3.** It judges 1.1.3 with its default features, which give blast area 2. With `alloc` alone, `postcard` brings 10 crates, and [10 is level 1](https://github.com/kalonji-tools/purba/blob/e197d628/docs/decisions/a-crate-joins-when-its-relief-exceeds-its-pain.md?plain=1#L72). I counted them by hand in `cargo tree -p postcard -e normal`: `cobs`, `proc-macro2`, `quote`, `serde`, `serde_core`, `serde_derive`, `syn`, `thiserror`, `thiserror-impl` and `unicode-ident`.
- **Relief is 2 for each.** With no crate for the bytes, purba writes a format of serde by hand, in 100 to 1,000 lines (judgement).

The trial ran each crate on the same `frame.rs`:

| | `postcard` | `rmp-serde` | `serde_json` |
|---|---|---|---|
| downloads a day, the mean of 30 days to 2026-12-28 | 930,030 | 454,815 | 7,947,665 |
| last commit of its repository | 2026-12-15 | 2025-12-23 | 2026-12-07 |
| new crates in the wheel | 2: `postcard`, `cobs` | 3: `rmp-serde`, `rmp`, `num-traits` | 1: `serde_json` |
| the facts of a case that passed | 38 bytes, 0.6 µs to write and read | 54 bytes, 1.2 µs | 290 bytes, 2.2 µs |
| 1 MiB of log lines | 1.00 MiB, 1.8 ms | 1.00 MiB, 2.1 ms | 1.23 MiB, 5.6 ms |

Each time is one run of a release build on one machine. No difference shows in a whole run: 2,000 cases took from 36.2 to 36.5 s on `main` and on each crate, in one run of each.

### serde is judged again

Its entry says blast area 2 and relief 2. [The architect scored that relief](https://github.com/kalonji-tools/purba/issues/960#issuecomment-6874866548) with the reason "no outcome is encoded today". This build ends that.

| | today | after this build | why |
|---|:-:|:-:|---|
| blast area | 2 | 3 | execution writes types of assertion, fixtures and `purba-errors` through the traits of serde that they derive (judgement) |
| relief | 2 | 3 | an honest outcome (judgement). purba decides each outcome from facts that cross in a frame. By hand, [the writer and the reader must take the fields in one order, and only a test checks it](https://github.com/kalonji-tools/purba/issues/1257) |
| pain | 1.93 | 2.43 | |

At blast area 3 and relief 2, `mise run lint:crates` refuses serde: `serde: pain 2.43, relief 2, fails score`.

**Trust.** `postcard` is [jamesmunns/postcard](https://github.com/jamesmunns/postcard), and `jamesmunns` alone publishes it on crates.io.

### An error crosses as its parts

[frame maps each message of the zygote to its bytes and back](https://github.com/kalonji-tools/purba/issues/1257) kept this code by hand for one reason: a `Deserialize` of `Error` lets any part build an internal error, and [clippy does not see it, L46](https://github.com/kalonji-tools/purba/blob/e197d628/docs/decisions/an-outcome-and-an-error-live-in-a-crate-that-links-no-python.md?plain=1#L46).
So `Error` derives no serde. `frame.rs` writes the parts of an error, and rebuilds it through [`internal`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/lib.rs?plain=1#L66), the one function of execution that builds an internal error:

```rust
Error(#[serde(with = "error")] Error),
```

In the trial, that takes 30 of the 99 lines. A test in `crates/errors` that asks to read an `Error` stops at `error[E0277]`.

### The changes

| file | change |
|---|---|
| `crates/execution/src/frame.rs` | `Message` derives serde. [The tags and the codes](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L133-L185), `Fields` and `Puts` leave. A frame is the length of the message in 4 bytes, and the message as `postcard` writes it |
| `crates/execution/src/facts.rs` | its five types derive serde |
| `crates/assertion`, `crates/fixtures` | `Verdict`, `Try`, `Swallowed` and `Changed` derive serde |
| `Cargo.lock` and the manifests | execution, assertion and fixtures name serde, and execution names `postcard` with `alloc` alone |
| `.config/crates.toml` | gains `postcard`, and the entry of serde changes as above. The `scored` of both names this comment |
| [A line beside an outcome travels whole](https://github.com/kalonji-tools/purba/blob/e197d628/docs/decisions/a-line-beside-an-outcome-travels-whole.md?plain=1#L36) | the words below, and a copy of this comment as evidence |

### The words of the record

Considered Options gains:

> - **`serde_json` writes the bytes of a frame.** It scored relief 2, and would join. The architect said: "I prefer not to use json for this section of the system". It writes the facts of a case that passed in 290 bytes, and `postcard` in 38.
> - **`rmp-serde` writes the bytes of a frame.** It scored relief 2, and would join. It had half the downloads of `postcard`, and its repository had no commit in the year before.

In the Decision Outcome, L36 becomes:

> - **serde derives the code that writes and reads a frame, and `postcard` writes its bytes.** `postcard` ignores the bytes left after a message, so `frame` refuses them.
> - **An error crosses as its parts, and `Error` derives no serde.** So the compiler refuses a part that builds an internal error by reading one.

The Downside gains:

> - **One person publishes `postcard`, and its next version, 2.0, is a release candidate.** Only `frame` calls it.
> - **`postcard` writes the kind of a message as [a number](https://postcard.jamesmunns.com/wire-format.html).** So a damaged frame can read as another message.

The Confirmation becomes:

> `mise run test:rust` runs two tests in `crates/execution/src/frame.rs`:
>
> - `each_message_reads_back_as_itself` writes each message as a frame, and reads it back as itself.
> - `a_frame_that_holds_no_message_reads_as_an_internal_error` reads a frame with a byte left over, and seven more that hold no message.
>
> No command refuses code that writes or reads a frame by hand, or an `Error` that derives serde. The reviewer looks for each.
>
> No command checks yet that one kind of frame carries each line beside an outcome.
> [Each line beside an outcome crosses in one kind of frame](https://github.com/kalonji-tools/purba/issues/1955) builds it.

### Choices that the issue does not make

- **The words of one internal error change.** [`the frame 'a' holds no message`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L293) becomes `a frame holds no message: <the reason>`, because no tag is left to name. Only a defect of purba prints it.
- **A frame whose text is not UTF-8 is a frame that holds no message.** On `main` its read fails, as when the pipe breaks. purba writes no such text.
- **The length in front of a message stays.** purba can then still read the frames after one that holds no message, as on `main`.
- **[The lines of `.config/needs.toml`](https://github.com/kalonji-tools/purba/blob/e197d628/docs/decisions/a-forecast-finds-the-crates-for-each-stated-need.md?plain=1#L71) and the shortlists stay.** They leave when the build of the part closes.

### The tests

The change adds no behaviour. [`each_message_reads_back_as_itself`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L991) covers it, and does not change.

Three tests and one helper spell the old bytes, so they change:

- [`a_frame_reads_back_as_its_tag_and_its_text`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L681) leaves, because no tag is left.
- [`a_frame_shorter_than_its_length_is_an_unexpected_end`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L704) cuts a real message.
- [`holding_no_message`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L1030) gives a frame of a kind that no message has.
- [`a_frame_that_holds_no_message_reads_as_an_internal_error`](https://github.com/kalonji-tools/purba/blob/e197d628/crates/execution/src/frame.rs?plain=1#L1037) keeps eight rows, in the bytes of `postcard`.

Assisted-by: Claude:claude-opus-5-6
