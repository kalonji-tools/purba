## Resolution

**A need is one line of `.config/needs.toml`, a register that a script and a gate read. The line holds the need's sentence and the crates.io keywords that find its crates. A record or an issue holds why, and the line links it.**

```toml
read-flags = { part = "command", need = "read the command's flags", words = ["args", "cli"], have = "pyo3 copies sys.argv, parsed by hand", stated = "https://github.com/kalonji-tools/purba/blob/2790c1e/CONTEXT.md#L181" }
```

| field | holds | rule |
|---|---|---|
| the key | a slug that names the need | unique in the file |
| `part` | the part or concern that the need belongs to | a part of [the order of design](https://github.com/kalonji-tools/purba/blob/af20414/LANDSCAPE.md#the-order-of-design) |
| `need` | the need, as one sentence | — |
| `words` | crates.io keywords | at least one. The forecast queries `keyword=<word>` for each |
| `have` | what std or a crate purba holds already does, when it meets the need only partly | optional |
| `stated` | a link to the line that states the need: a record, `LANDSCAPE.md`, `CONTEXT.md`, an issue, or a comment | present |

### The four questions

1. **The form.** A sentence and a list of keywords, in one line of TOML. The sentence is for a person, and the keywords are for the query. The pinned `yq` 4 reads a TOML table written on one line, and it refuses a broken one.
2. **The home.** One register file in the tree. An issue cannot hold the line, but `stated` can link an open or a closed issue. [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/af20414/docs/decisions/a-register-belongs-to-one-location.md) found that 0 of 1,317 issues sent through the API kept the structure of a form, and no gate reads an issue body.
3. **A need that purba meets already has no line.** It is met when std or a crate purba holds does it with a call. A need met only partly keeps its line and names what meets it in `have`. A better crate than one purba holds stays out of scope, as the map says.
4. **A line leaves when the design in depth of its part merges.** This is the rule of an order line in `LANDSCAPE.md`. A need that the design leaves open moves to the part that decides it, so its `part` changes.

### Why keywords, and not the need's own words

[How do tools and projects find the crates that could meet a stated need?](https://github.com/kalonji-tools/purba/issues/994#issuecomment-6891284107) found that the need's own words find at best 20 of 41 crates, and 15 crates in no mode. A probe on 2026-11-15 queried `keyword=<word>&sort=recent-downloads&per_page=50` for 17 words that a person could pick in the words of crates. 14 of the 15 came up in a top 50, and 11 of them in a top 3. `postcard` did not come up.

⚠️ The probe gives an upper bound. Its author picked the words and knew the crates.

A free-word query (`q=`) stems and reads each README. `q=parse` matched 49,623 crates, and `nom`, `pest` and `winnow` were not in its top 50.

### Which of the 24 needs get a line

Of the 24 needs in [`research/future-crates.md` § 1](https://github.com/kalonji-tools/purba/blob/8607015ff23c21b1c41fea9d17c6f693502f6679/research/future-crates.md#1-the-needs), 12 get a line: S3, P1, C1, Sel1, Sel2, E1, D2, D3, D5, R1, R2 and Cmd1.
12 get none, because a call to std or to a crate purba holds meets them: S1, S2, P2, C2, Sel3, Seam1, F1, A1, E2, D1, D4 and R3.
The inferred needs I1 to I6 get no line until a person states each one.

### The gate

A new task, `lint:needs`, refuses a line when:

- its `part` is not in the order of design,
- `words` is empty, or
- `stated` is missing.

The gate does not fetch a link, and it does not ask crates.io whether a keyword exists. The forecast reports a keyword with no crate.

### Considered options

| question | picked | lost |
|---|---|---|
| the form | sentence + keywords | the sentence only; the sentence + seed crates, which finds no new crate |
| the home | one register file | a marker beside each stating line; the issue body |
| a met need | no line, `have` when partly | a `met` field; no field |
| when a line leaves | when the part's design merges | when each need is decided; never |
| the syntax | TOML on one line, slug key | columns, as `.config/readers`; the research's codes as keys |
| `words` | crates.io keywords | free words |
| `stated` | any link, present | a path in the tree only; a link that the gate resolves |
| the gate | `lint:needs` | inside `lint:crates`; no gate |
| met | a call to std or a held crate | met only where the research found no crate; a person judges each |

Building the register, its 12 lines, its entry in `.config/readers` and `lint:needs` is build work. The map files it when the spec is agreed.

Assisted-by: Claude:claude-opus-5-5
