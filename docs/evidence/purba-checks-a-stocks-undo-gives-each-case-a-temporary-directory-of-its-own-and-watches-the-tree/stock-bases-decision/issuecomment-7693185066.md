## Resolved

**A base of a stock sits in the bases of the stock's class, and the kit builds each base in Rust as a frozen class with no field. purba refuses a stock that subclasses both `Samples` and `Checkpoints`, and a stock with a method that is `async` or that yields. A stock names another stock through a `use(…)` in its `__init__`, as a fixture does. The stub of `use` takes the class of a stock, and gives the stock's value.** The person decided this in two rounds of a grilling, on 2026-12-14.

The answer of the bases to each row of [the seam's checklist](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L51-L69):

1. **Its slot.** A base sits in the bases of the class of a stock. The entry Slot of `CONTEXT.md` widens again, to: "Where a piece sits in a test or a fixture: on the `def`, in a typed default, in the body, as a value of another piece, at the module's level, bound to a name, or in the bases of a class." L42 of the seam's record widens the same way.
2. **What selection reads.** Nothing. The class of a stock can sit in another module, and selection reads only the text of a `use(…)`.
3. **Its fit.** `use(…)` names the class of a stock, and a case may pick a stock, as the record of a case's forms says. A case that `skip_if` switched off builds no stock. A known failure, a tag and a suppression fit beside a stock. A stock subclasses `Fingerprints`, and one of `Samples` and `Checkpoints`. A stock may name another stock, or a fixture, through a `use(…)` in a parameter of its `__init__`. Fixtures then builds that input before the stock, and undoes the stock before that input.
4. **Its strict checks.** `stock-without-fingerprints`, `stock-parameter-set`, `stock-changed-in-reading` and `stock-left-changed` stay as on `main`. A value that a case sets for a parameter of a stock's `__init__`, also through a nested `use(…)`, is `stock-parameter-set`. The bases add no name.
5. **A pair that does not fit.** `Samples` and `Checkpoints` on one stock. It is a project error with no name and no bracket, as a stock with neither is.
6. **The data that it hands on.** A base hands fixtures the class of a stock and its methods, which are live objects, inside the case's process. Out of that process go only the name of the stock, the method, the line, and the two fingerprints as text. The exception that L47 of the seam's record gains for `use` covers the bases too.
7. **A new kind of outcome.** None.
8. **A name that the tester invents.** None. The class of a stock is a name that the module binds.
9. **A term of a query.** None.
10. **An interrupt.** A first interrupt still undoes each stock in reverse order, and checks each `restore`. A second interrupt skips the undo. Both stay as on `main`.
11. **A dial.** None.
12. **Its type stub.** The probe below ran this stub:

    ```python
    class Samples[T]:
        @abstractmethod
        def sample(self) -> T: ...
        @abstractmethod
        def discard(self, value: T, /) -> None: ...

    class Checkpoints[T, M]:
        @abstractmethod
        def open(self) -> T: ...
        @abstractmethod
        def checkpoint(self, value: T, /) -> M: ...
        @abstractmethod
        def restore(self, value: T, mark: M, /) -> None: ...

    class Fingerprints[T]:
        @abstractmethod
        def fingerprint(self, value: T, /) -> object: ...

    @overload
    def use[**P, T](fixture: Callable[P, Samples[T]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
    @overload
    def use[**P, T, M](fixture: Callable[P, Checkpoints[T, M]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
    @overload
    def use[**P, T](fixture: Callable[P, T], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
    ```

    The stub declares no `ABC`, since the bases have none at run time. pyright and ty flag a method that is `async` or that yields, a key that the stock does not take, a value of the wrong type, and an input whose type differs from the stock's value. Both pass a value that a `use(…)` sets for a stock, so execution refuses it as `stock-parameter-set`.
13. **Each Python, abi3 and the free-threaded build.** Each base is a class of the kit in Rust, `#[pyclass(subclass, generic, frozen)]`, with no field. Its `#[new]` takes `*args` and `**kwargs`, so that a stock's `__init__` gets its inputs, and refuses a class that lacks a method of its base. One `abi3` wheel built them on 3.12, 3.13 and 3.14. A free-threaded Python needs a wheel of its own, as for every piece.
14. **Outside a run.** The class of a stock is a plain class, which a tester can build and call by hand. The kit refuses to build a stock that lacks a method of its base.
15. **The report.** A case that passes shows no stock. Each breach of a stock prints the line that the records on `main` give it.

Also decided:

- **purba refuses a stock that subclasses both `Samples` and `Checkpoints`, as it refuses a stock that subclasses neither.** `sample` and `open` would each give a value for one input. L77, L78 and L84 of the record of a stock's undo say "or both", and change.
- **Execution refuses a stock with a method that is an `async def`, an async generator function or a generator function, before fixtures builds the first input of the case.** It refuses a fixture of that kind at the same point. It also refuses the case when a method of a stock gives a coroutine or an async generator. The refusal of an `async` method lifts when purba runs an async test, as the refusal of an async fixture does. The refusal of a method that yields stays, since `discard` and `restore` undo the stock.
- **A parameter of a stock's `__init__` follows the rules of a fixture's parameter.** Execution refuses a parameter with no default, and a cycle. purba blocks a later case that takes a changed stock through another stock, as through the default of a fixture.
- **A stock that lacks a method of its base is a project error as the module loads, with no name and no bracket.** pyright and ty pass such a stock.
- **The words of each new line are a sketch that owes a blind rating, with no issue,** as for `use`.
- **The answers ride along the records of `use` and `case`.** [Write the records of use, case and the bases of a stock as pieces of the kit](https://github.com/kalonji-tools/purba/issues/1527) writes them. All three edit the entry Slot, L42 and L47 of the seam's record, and the stub of `use`. The code of the bases waits on the build of fixtures, as the code of `use` does.

| fact that the person weighed | source |
|---|---|
| the kit's code is Rust, a piece joins the kit through its own issue, and a piece sits in one of three slots | [the seam's record, L39-L42](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L39-L42) |
| a piece hands its part data, and never a live object | [the same, L47](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L47) |
| the entry Slot names where a piece sits in a test only | [`CONTEXT.md` L341](https://github.com/kalonji-tools/purba/blob/0c7fc264/CONTEXT.md?plain=1#L341) |
| a stock subclasses `Fingerprints`, and `Samples`, `Checkpoints` or both; no line says what a stock with both does | [the record of a stock's undo, L77-L78 and L84](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L77-L84) |
| a stock with neither `Samples` nor `Checkpoints` is a project error with no name, and a stock with no `Fingerprints` is `stock-without-fingerprints` | [the same, L118-L119](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L118-L119) |
| purba blocks a later case that takes a changed stock, directly or through the default of a fixture | [the same, L87](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L87) |
| the 1015 runner calls the class of a stock with only the values that a case sets, and runs a stock with both bases as `Samples` | [`run.py` L2252-L2253 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2252-L2253) |
| a value that a case sets for a parameter of a stock is `stock-parameter-set`, and a suppression lets the case run | [the record of a case's forms, L71 and L81](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L71-L81) |
| execution refuses an async fixture before any input builds, and a fixture's value that is a coroutine after the call; no record says what purba does with a stock whose method is an `async def` | [the record of an async fixture, L46-L47 and L55](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L46-L55) |
| execution refuses a fixture whose function yields before any input builds; no record says what purba does with a stock whose method yields | [the record of a fixture that yields, L51 and L63](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L51-L63) |
| fixtures builds the inputs of a fixture before the fixture, and a stock that needs another stock only at its undo breaks the undo | [the record of the undo's order, L59 and L80](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L59-L80) |
| execution refuses a parameter of a fixture with no default, and a cycle of fixtures | [the record that a test returns nothing, L114](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L114) |
| pip refuses the `abi3` wheel on a free-threaded Python | [the record that purba runs inside the tester's interpreter, L54](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/purba-runs-inside-the-testers-interpreter.md?plain=1#L54) |
| the kit uses PyO3 0.29.2, and the extension module builds for `abi3-py312` | [`Cargo.toml` L18](https://github.com/kalonji-tools/purba/blob/0c7fc264/Cargo.toml#L18), [`crates/purba/Cargo.toml` L22](https://github.com/kalonji-tools/purba/blob/0c7fc264/crates/purba/Cargo.toml#L22) |
| a frozen class of PyO3 with no field builds a class with two bases, and a class that is not frozen does not; PyO3 has no abstract method | the probe of the bases below |
| pyright and ty flag the same lines with the stub above, and pass a value that a `use(…)` sets for a stock | the probe of the stub below |

<details>
<summary>The probe of the bases: PyO3 0.29.2, maturin 1.15.0, rustc nightly-2026-12-07</summary>

One `cp312-abi3` wheel ran on 3.12.15, 3.13.13 and 3.14.4. One `cp314-cp314t` wheel ran on 3.14.10 and 3.14.7, both free-threaded. Each tester class subclassed two or three bases, as `class UsersDb(Checkpoints[Path, int], Fingerprints[Path])` does.

| candidate | `Checkpoints[Path, int]` | two or three bases | a missing method | `isinstance` |
|---|---|---|---|---|
| the prototype's classes of `abc`, as a control | builds | builds | refused | holds |
| `#[pyclass(subclass, generic, frozen)]`, no field, a check by hand in `#[new]` | builds | builds | refused | holds |
| the same, with no check | builds | builds | builds | holds |
| the same, not frozen | builds | `TypeError: multiple bases have instance lay-out conflict` | not reached | not reached |
| Rust runs Python source as the module loads | builds | builds | refused | holds |

Each row was the same on the five Pythons. The `__basicsize__` of a frozen base with no field is the one of `object`. A base that is not frozen holds 8 more bytes, which gives the conflict. The `abi3` wheel does not load on a free-threaded Python: `SystemError: init function of stockprobe returned uninitialized object`.

A stock whose `__init__` takes `server` first failed in the frozen candidate: `TypeError: Checkpoints.__new__() got an unexpected keyword argument 'server'`. With `#[pyo3(signature = (*_args, **_kwargs))]` on `#[new]`, `Users()`, `Users(server='up')` and `Users('up')` built on 3.12.15 and 3.14.4, and the four columns above held.

</details>

<details>
<summary>The probe of the stub: pyright 1.1.414 in strict mode, and ty 0.0.113</summary>

| line of the probe | the decided stub | overloads of `type[Samples[T]]`, with no keys | the general overload only |
|---|---|---|---|
| `def __init__(self, rows: int = 3, server: Url = use(Server))`, in a stock | passes, passes | passes, passes | flags, flags |
| `async def sample`, a `sample` that yields, `async def discard` | flags, flags | flags, flags | flags, flags |
| `use(UsersDb)` and `use(Server)` | passes, passes | passes, passes | flags, flags |
| `use(UsersDb, rows=5)` | passes, passes | flags, flags | flags, flags |
| `use(UsersDb, nope=5)`, and `use(UsersDb, rows="5")` | flags, flags | flags, flags | flags, flags |
| `db: Url = use(UsersDb)`, where the stock gives `Path` | flags, flags | flags, flags | flags, flags |
| `use(…)` of a stock with no `restore`, of a stock with both bases, of `Samples[Url]` with `Fingerprints[Path]`, and of a stock with an `async def sample` | passes, passes | passes, passes | flags, flags |

The decided stub with `ABC` on each base flags the same lines in both checkers.

</details>

The options that the person rejected:

- **The entry Slot keeps its places, and L42 of the seam's record says that a base sits in no slot.** A piece would then sit outside every slot.
- **A stock with both bases runs as `Samples`, as the 1015 runner does.** `open`, `checkpoint` and `restore` would never run, and no line would say so.
- **A stock with both bases runs both.** `sample` and `open` would each give a value for one input.
- **Only a type checker flags a method that is `async` or that yields.** The test would get a coroutine, or `discard` would give a coroutine that never runs.
- **purba awaits an `async` method.** That needs a loop and a task, which the design of execution has not decided.
- **Execution refuses a `use(…)` in a stock's `__init__`.** The tester would order the stocks through the order of the test's parameters, and L80 of the record of the undo's order would stay.
- **Rust runs Python source as the kit loads, and the bases are classes of `abc`.** The kit would hold Python, as an exception to L39 of the seam's record.
- **The overloads of `use` take `type[Samples[T]]` and `type[Checkpoints[T, M]]`, with no keys.** A type checker would flag a value that a `use(…)` sets for a stock, even where a suppression lets the case run.
- **The stub keeps only the general overload of `use`.** A type checker would flag each `use(…)` of a stock, since it would give the class, and not the value.
- **A task of its own writes the records of the bases.** Two pull requests would edit the entry Slot, L42 and L47 of the seam's record, and the stub of `use`.

The costs that the person accepted:

- **Each base is frozen, and holds no field.** A base that is not frozen breaks each class with two bases.
- **The kit checks a missing method by hand, since PyO3 has no abstract method.** Its message differs from the message of `abc`.
- **A type checker passes a stock that lacks a method, and only purba refuses it.**
- **Nothing refuses a stock whose `Samples` and `Fingerprints` take two types.** pyright and ty pass `Samples[Url]` with `Fingerprints[Path]`.
- **A type checker passes a value that a `use(…)` sets for a stock, and only execution refuses it.**
- **The records of the bases wait on the rating of a value by position,** since they ride along the records of `use`.

Not decided: the words of the new lines. They are sketches. Not checked: the frozen candidate with the new `#[new]` on a free-threaded Python, a base built inside `crates/kit`, and the pickling of a stock. No code of the bases ran in purba.

Assisted-by: Claude:claude-opus-5-5
