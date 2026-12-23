# Command lends one parse to selection and assertion

## Context and Problem Statement

Selection and assertion both need the AST of a selected module, and no other part needs the tree.
[purba parses Python with ruff](purba-parses-python-with-ruff.md#decision-outcome) makes one parser, and says nothing about how often it parses.

| fact | source |
|---|---|
| ruff parse of loguru's 50 test modules | 3.48 ms, [issuecomment-6179050920.md L5, L7, L15, L18](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6179050920.md) |
| CPython `compile()` of the same modules | 44.9 ms, [issuecomment-6179050920.md L15, L22](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6179050920.md) |
| assertion's rewrite of the same modules | about 6% of a ruff parse timed beside it, [issuecomment-6222966987.md L5, L10, L15, L17-L19](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6222966987.md) |
| live bytes of a kept tree and its source | 10.0 times the bytes of the source, [issuecomment-6179050920.md L15, L26](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6179050920.md) |
| the parser leaves every `NodeIndex` empty, and no AST node is serializable | [issuecomment-6176414882.md L7, L10, L12](../evidence/command-lends-one-parse-to-selection-and-assertion/parse-once-research/issuecomment-6176414882.md) |
| only selection and assertion use the tree. Execution, fixtures and reporting want a fact from it in depth, and command and dispatch want nothing | [issuecomment-6185440346.md L3](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6185440346.md) |
| a crate that names its consumers and is named by them makes a cycle, which Cargo refuses | [issuecomment-6185440346.md L15, L17](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6185440346.md) |
| execution can pass a database on while it names only assertion's interface | [issuecomment-6185440346.md L1, L24](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/issuecomment-6185440346.md) |

## Considered Options

- **Each part asks parsing for the module, and parsing reads on each request.** Parsing parses each module twice, from a file that can change between the two reads. Each worker needs a parser.
- **The tree travels to each part that wants it.** No ruff node crosses a process. Execution, fixtures and reporting would depend on ruff's types for one fact each.
- **Parsing keeps each tree for the run.** A kept tree holds far more than its source, to save a parse that costs a fraction of `compile()`.
- **Parsing keeps the text, so each file is read once.** One parse before the run already gives each part one text.
- **Selection reads the file and hands the text to parsing.** A second part then opens test files, and parsing parses a text it did not read.
- **A database with one interface for each part.** `&dyn Db` passes through every call, and a run whose order is fixed repays no database.
- **One walk calls each consumer registered with parsing.** Assertion sees each module before selection decides, which breaks lazy work.
- **Selection calls assertion's rewrite.** Selection then holds two jobs.
- **A node travels as a `NodeIndex`, or as a kind and a range.** The parser leaves every index empty, and a later part wants a fact, not a node.
- **Assertion changes a copy of the tree.** A tree goes back to source only through one more ruff crate, or a Python `ast` that assertion builds across the seam.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** command

**Command lends one parse of each module to selection, and then to assertion's rewrite.**

```mermaid
sequenceDiagram
  loop each module, before the run
    command->>parsing: its path
    parsing-->>command: the tree, from the file it reads
    Note over command: holds the tree while selection, then assertion, reads it
    command->>selection: lends the tree
    selection-->>command: each selected test
    opt selection selected a test
      command->>assertion: lends the tree, and the names of the selected tests
      assertion-->>command: the source text, spliced at node ranges, the tree unchanged
    end
  end
  command->>execution: each rewritten text and its selected tests, so a worker in another process needs no parser
  Note over command,execution: only facts cross a part, as plain data
```

[A worker loads each module once, and command hands each module once](a-worker-loads-each-module-once.md#decision-outcome) holds how often a module crosses and loads.
[Each fact about a run is found once, by the part that sees it, and crosses as plain data](each-fact-is-found-once-by-the-part-that-sees-it.md#decision-outcome) holds why only facts cross a part, as plain data.

**Downside:**

- **Assertion rewrites every selected module before the first test runs.** The rewrite costs a small share of the parse. The run holds each rewritten text, about the size of its source, until that module loads.
- **Command uses parsing and assertion.** A change to either interface edits command.
- **Assertion works at two times.** Its rewrite runs before the run, and its load runs when execution imports the module.

## Confirmation

`mise run test:rust` checks that parsing reads a module by its path.
It also checks that selection names the tests of a parse.
The same command checks that assertion's rewrite splices the text of a parse.
It checks that command runs the selected tests of a module, and returns the exit code.
`mise run test:rust` does not check that command rewrites only a module where selection selected a test.
It does not check that command drops the tree before the run.

## Evidence

- **[shared-ast-measurements](../evidence/command-lends-one-parse-to-selection-and-assertion/shared-ast-measurements/).** The agent's first measurement, its findings and its second measurement on [Which pattern lets purba's parts share one parsed AST?](https://github.com/kalonji-tools/purba/issues/580), as they read on 2026-10-14, 2026-10-15 and 2026-10-16. The measurements give the time of a ruff parse, CPython's `compile()` and assertion's rewrite on loguru's 50 test modules. The findings name the parts that use the tree, and how other tools let stages share one parse.
- **[parse-once-research](../evidence/command-lends-one-parse-to-selection-and-assertion/parse-once-research/).** The agent's resolution of [How do tools that parse Python once let every later stage use the same AST?](https://github.com/kalonji-tools/purba/issues/578), as it read on 2026-10-14. It finds that no tool it read passes one AST through callers that do not use it. It checks six claims against the source of the 0.0.17 ruff crates, and corrects one.
