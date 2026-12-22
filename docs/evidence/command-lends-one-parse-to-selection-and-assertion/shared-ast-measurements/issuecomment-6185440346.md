## Findings: which parts use an AST, and how stages register with one parse

The review of [the draft record](https://github.com/kalonji-tools/purba/pull/584) asked whether the other parts would use the AST, and asked to challenge the wiring. Only selection and assertion need the tree. Execution, fixtures and reporting each want a small fact from it in depth, and command and dispatch want nothing. Every tool that lets stages register with one parse keeps one owner of the walk, and the walk runs when the module is parsed.

| part | at the skeleton | in depth | evidence |
|---|---|---|---|
| command | no use | no use | inference |
| selection | the tree | the tree | rtest collects with `ruff_python_parser` |
| dispatch | no use | no use | pytest-xdist and rtest group by the identity string |
| execution | no use | parameter names and types | pytest reads them with `inspect.signature`, and its own TODO says to ask the collected node |
| fixtures | no use | maybe: where a fixture is defined, without an import | ruff finds `pytest.fixture` statically |
| assertion | the tree | the tree | its rewrite exists before the import |
| reporting | the text of an assert, as data | the range of a statement | pytest calls `ast.parse` when it reports |

| pattern | a tool that does it | what it does to the arrows |
|---|---|---|
| one walk calls each consumer registered for a node kind | ruff's linter, pylint, libcst `visit_batched` | parsing that names its consumers is a cycle, and Cargo refuses it (probe) |
| consumers declare a product, and the owner computes each once | libcst `METADATA_DEPENDENCIES`, flake8 | the products are plain data, so they reach a worker in another process |
| a database with one trait for each crate | ty, on `ruff_db::Db` | no part gains an arrow, and the root gains one to every part (probe) |
| parsing owns a subscriber trait, and a root wires it | Sphinx `connect` and `emit` | the arrows to parsing stay, and the root gains one to each subscriber (probe) |
| registration at link time | `inventory` | no arrow, so the check on the diagram cannot see the wiring |
| parse again, and only the product travels | flake8's pool, pytest-xdist workers | as the draft |

- **The draft's rejection of a database is false as worded.** A probe compiled execution passing the database while it names only assertion's trait.
- **A walk at parse time reaches assertion only if its rewrite moves to selection time.** Assertion works at the import, possibly in another process, and no ruff node crosses a process.

[The note at `be149d7`](https://github.com/kalonji-tools/purba/blob/be149d7069723d07d9c0c124c120607351536a30/research/ast-consumers-and-bus.md) holds each source permalink, the Rust sketches, and what was not verified.

Assisted-by: Claude:claude-opus-5-5
