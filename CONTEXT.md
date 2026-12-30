# purba

purba is a test framework for Python, written in Rust. purba runs the tests of each [test file](#test-file) under a path, through its [walking skeleton](#walking-skeleton).

This file is the source of truth for what a word means here. A decision record states what purba decided and links to this file for the words it uses.

## Language

### Acceptance

The statement that purba has taken a commit into `main`. A workflow derives it from the approval of a person whose account has write access, so it cannot disagree with the approval it reports.

### Actor

A role that reads purba. It names nobody, and one entity occupies several.

### Alias

A [query](#query) saved under a name in `[tool.purba.queries]`, which a query can name in its place.

### Architect

The [actor](#actor) that chooses purba's direction and is answerable for what that direction costs.

### Area

The kind of work a [record](#record) decides something in: product design, one [part](#part) or [concern](#concern), the pull-request workflow, writing, or repository tooling. A record names each area it decides something in.

### Arrange, act, assert

The layout of a [test](#test): the lines before its first [expectation](#expectation) arrange and act, and its expectations assert.

### Artifact

Anything purba writes for a [reader](#reader), and never a file that a workflow uploads from a job. It is rewritten in place until its direction is agreed, and frozen after.

### Base folder

The first folder, from the folder of a test module up, that holds no `__init__.py` or whose name is not an identifier.

### Blast area

How far a crate reaches into purba: the [parts](#part) that name it, and the crates it brings with it.

### Blind rating

A score of each [form](#form) of a choice on each criterion, by raters who do not know which form is new.

### Blocked test

A selected test that an error, or a [case](#case) that purba killed at its [time limit](#time-limit), kept from running, or that gave a [project error](#project-error) as it ran, such as a case that checked nothing, so it has no [outcome](#outcome).

### Candidate

A third-party Python project, pinned to a commit, whose tests decide when a [milestone](#milestone) is done.

### Case

One call of a [test](#test), which a [run](#run) gives at most one [outcome](#outcome). Each `case(…)` of a test's own module that names the test, and has a name of its own, is a case of it under that name, and a test that no such `case(…)` names is one case, under the test's own name.

### Claim

A sentence that states a fact, which a command or a link can decide. A sentence that judges is not one.

### Claim walk

The author's check of each [claim](#claim) in its own draft, before it posts the draft.

### Coder

The [actor](#actor) that implements a settled decision in code.

### Commit message

The [location](#location) that carries what must outlive the review that produced it. Its subject is the changelog entry.

### Concern

A rule or mechanism that two or more [parts](#part) follow, and that no part owns. Like a part, each concern is designed in depth on its own.

### Configuration level

A place that sets a [dial](#dial): code, the command line, the environment, the [project's file](#projects-file), the user's file or the system's file.

### Count

What a [run](#run) met, in numbers: each [case](#case) once, by its [outcome](#outcome) or as a [blocked](#blocked-test) or [unreached test](#unreached-test), and each error once, by its [kind](#kind). Reporting prints it on stdout below each line of the run, save the line that reruns the failures and the lines of the [random seed](#random-seed). It renders the exit code from the count.

### Daily check

A check that runs on `main` once a day and refuses no merge. It is no [gate](#gate).

### Debrief

A comment on a merged [pull request](#pull-request) that says where the change differs from its [implementation plan](#implementation-plan). It is owed only where the two differ.

### Design spec

The body of an [issue](#issue), or a comment on it, that states what a change must do and what was rejected. An issue is specified once its type is set, which declares that the person who decides agrees to the spec.

### Desired-state suite

A [candidate's](#candidate) tests, restated for purba before purba can run them. The person approves it before the build starts.

### Dial

A value of configuration that changes how purba behaves. The [part](#part) that reads it declares it, and a [configuration level](#configuration-level) sets it.

### Entity

A being that can take the role of an [actor](#actor). A person and an agent are each one.

### Evidence

A result or excerpt that a [record](#record) cites to back a [claim](#claim), from a file, a comment, the body of an [issue](#issue) or the log of a CI run. Its home in git keeps a whole copy in an item, one folder for each run, research or cited issue, and not on the branch or on GitHub.

### Expectation

An assert at the end of a [test's](#test) body, or at the end of the body of a `with` that comes just before such asserts or that ends the body, at any depth, with only other expectations, or tuple asserts, after it, and that is no tuple assert itself. Selection asks that it compare two values by one operator, with an expected value on one side: a literal, or an input that each case gives a literal, alone or inside a list, a tuple, a set or a dict. Or it takes one of four forms: `not x`, `isinstance(x, T)`, `x.startswith(y)` or `x.endswith(y)`, where `T` is a class by its name, or an input that each case gives one, and `y` is an expected value. Or it checks each item of an `all()` or an `any()` by one of these. Selection refuses one in none of these. An `approx` of a literal counts as a literal, except where it is an item of a set or a key of a dict. purba reads each expectation in each [case](#case), and gives the case its [outcome](#outcome) from those readings. An assert in the place of an expectation inside a `raises` or a `warns` is no expectation. It is part of the act, and keeps the form of an expectation.

### Fit

Whether two [forms](#form), each a [piece](#piece) or a `# purba:` comment, may sit on one [test](#test) or one fixture. Two forms that do not fit are a [project error](#project-error).

### Form

The text that a [tester](#tester) writes in a [test](#test), or reads in the report of a [run](#run), apart from what it means. Two forms can mean the same thing.

### Gate

A check that refuses a merge. A rule nothing refuses is a convention rather than a gate.

### Guard

The process that purba forks before the first [holder](#holder) and the first [zygote](#zygote) of a [run](#run). It ends the other processes of the run when purba dies, and stops each [case](#case) at its [time limit](#time-limit).

### Handler

The [actor](#actor) that writes the instructions an agent acts on.

### Holder

A process that imports the libraries at the top of a module, and forks the [zygote](#zygote) of that module. It runs no [test](#test).

### Implementation plan

What the author of a [pull request](#pull-request) writes to say how the change is built. The [reviewer](#reviewer) reads it, and so does whoever later fixes or maintains the code.

### Input

A value that a [test](#test) or a fixture names by its fixture, `use(…)`, in the default of a parameter, or that each case of a test with cases names.

### Integrator

The [actor](#actor) that wires purba's machine-readable output into another system.

### Internal error

An error that a [part](#part) sees in purba itself: a panic, or an error that purba never expects. A [tester](#tester) reports it as a bug in purba.

### Interrupt

A signal that asks a [run](#run) to stop: SIGINT, SIGTERM or SIGHUP. It is not an error, and purba charges no [test](#test) or module with a failure.

### Invariant

A rule that two or more [parts](#part) follow, written as an absence. Unlike a [concern](#concern), it needs no design of its own.

### Invocation error

An error that a [part](#part) sees in how a [run](#run) was started or where it runs: an argument, a path the [tester](#tester) typed, data purba cannot take, or a place purba cannot write. The tester fixes it in the command or where it runs.

### Issue

A unit of work, holding a question to settle or a task to do.

_Avoid_: ticket

### Kind

Whether an error is a [project error](#project-error), an [internal error](#internal-error) or an [invocation error](#invocation-error). The [part](#part) that first sees the error names its kind.

### Kit

The [part](#part) that holds each [piece](#piece).

### Known failure

A test whose code under test has a known bug, which a tester marks with `# purba: known_failure[<reason>]`. It is also the [outcome](#outcome) of the test's [case](#case) when the case fails. A known failure whose case passes fails.

### Landscape

purba seen whole, in one file, at the level of its parts. It states purba's purpose, surroundings, division, [invariants](#invariant), cross-cutting [concerns](#concern) and [risks](#risk), and the order in which each part and concern is designed in depth.

### Lane

A set of lints that `Quality` runs when a [pull request](#pull-request) changes a path that one of them reads. The lane `always` runs on every pull request.

### Layer

One of the five places where a test of purba runs: Rust unit tests, the tests under `crates/*/tests`, the `bats` tests of its scripts, the tests inside a cargo script, and the end-to-end tests on the wheel.

### Liability

A statement about who is answerable for a change. Each one is written from the act that makes it true.

### Library author

The [actor](#actor) that builds a library against purba's [public surface](#public-surface), which a test imports by name.

### Location

A place purba writes into. A [commit message](#commit-message), an [issue](#issue) and `docs/decisions/` are three of them.

### Lost job

A job that GitHub cancels before any runner takes it, so it ran no step. A [daily check](#daily-check) waits for the next day rather than failing on it.

### Maintainer

A person who holds write access to this repository. It is not an [actor](#actor), because it names who somebody is rather than what they read.

### Milestone

A set of [issues](#issue) that a pinned [candidate](#candidate) decides is done. GitHub's milestone object carries it, so purba never uses a milestone for a release.

### Notice

A line that starts with `⚠`, names no [strict check](#strict-check), and refuses nothing. purba prints it under the line of a [case](#case), after the lines of its [outcome](#outcome), or above the first line of the [run](#run). It changes no count and no exit code. A [private name](#private-name) that a [test's](#test) body reads gives one under its case. A [root](#root) that purba found by a step of `PURBA_IMPLICIT_ROOT` gives one above the run.

### Origin

The statement that a contributor has the right to submit a contribution. Only a person can make it, so no workflow writes one.

### Outcome

What a [run](#run) says about one [case](#case) that it reached and that nothing blocked: passed, failed, raised, [known failure](#known-failure), timed out, skipped or interrupted. A case in which no [expectation](#expectation) and no [piece](#piece) in the test's body ran has no outcome, and gives a [project error](#project-error). A skipped case runs no expectation, and that gives no project error.

### Outside contribution

Work offered from a fork. It is applied to a branch in this repository rather than merged from the fork.

### Packager

The [actor](#actor) that builds purba's distributions and ships them into environments it does not control.

### Pain

What a crate costs purba: its [blast area](#blast-area), and the other factors of keeping it.

### Part

A division of purba with one responsibility and one interface. Each part is designed in depth on its own, and its code may be Rust, Python or both.

### Patch

A change that a test makes, itself or through a library, to a value outside the test, such as `lending.Library = Stub` or a call of `unittest.mock`'s `patch`. It puts a [stand-in](#stand-in) where the code under test reaches the real value.

### Piece

A name that a [test](#test) imports from purba.

### Post pass

A read of a branch, after the implementation, for what can be removed or improved, and for each breach of a [record](#record) whose [reach](#reach) the change touches. It leaves its findings as a comment on the [pull request](#pull-request).

### Practice tier

The [strict checks](#strict-check) whose violation a [suppression](#suppression) turns into a warning, so that the test runs.

### Private name

A name that starts with `_`, written as an attribute or imported from another module, or a name imported through a part of a module's path that starts with `_`. A name that starts and ends with `__`, such as `__len__`, is not one. purba reports each one that a [test's](#test) body reads, and refuses none.

### Probe

A comment that holds a command, the head it ran on, and its output, so that it decides a [claim](#claim).

### Project error

An error that a [part](#part) sees in the [tester's](#tester) code, other than a test's [outcome](#outcome). A module that does not parse or load, a test purba refuses to call, and an exception that no test's call raised are each one.

### Project's file

The `pyproject.toml` that holds `[tool.purba]`.

### Prose

The sentences of a [record](#record) outside its headings, its [reach](#reach), tables, fenced blocks and quotations.

### Public surface

What a [tester](#tester), a [library author](#library-author) or an [integrator](#integrator) can depend on: the names a test imports, the `# purba:` comments it carries, the command's flags and exit code, the data purba writes, and the format of its configuration.

### Published comment

A comment that purba renders to a [reader](#reader) outside the tree, through a documentation site, a type stub or a language's own help.

### Pull request

The [location](#location) that holds the discussion of how a change was implemented. That discussion stays here and never reaches the [commit message](#commit-message), because the review consumes it.

### Query

The text that names the [tests](#test) of a [run](#run).

### Random seed

The number from which purba derives each seed that it gives in a [run](#run). The [dial](#dial) `random-seed` sets it, or else purba draws it.

### Reach

The [locations](#location) a [record](#record) applies to. It names every location where a change makes the record apply, and a location with no path counts.

### Reader

An [actor](#actor) that a [location](#location) serves. A location inherits its readers from the path tree.

### Reading

One read of an [expectation](#expectation) in a [case](#case), and the value that it reads: the side of a comparison that is not the expected value, the `x` of one of the four forms, what the `for` of an `all()` or an `any()` in one of these forms loops over, or else its whole condition. The expected value is the side that is a literal, or the right side when both are. Where neither is a literal, it is the side that holds an input of the test, alone or inside a list, a tuple, a set or a dict, or the right side when both do.

### Record

A Markdown file under `docs/decisions/`, titled with a proposition, that reads as current state. It is replaced rather than annotated.

### Refusal

The [location](#location) a check writes into when it turns down a contributor's work, or the line purba prints when it turns down a [tester's](#tester) code or configuration. What a check writes when it cannot run is not a refusal.

### Register

How information is distributed within one [location](#location). A register belongs to one location and is never compared across two.

### Relief

What a crate spares purba: the code purba would write without it, or the quality it serves.

### Repair

A change that restores what a [record](#record), a [design spec](#design-spec) or a [gate](#gate) already requires. It carries no decision.

### Replay

A process that the [zygote](#zygote) forks to run a [test](#test) again, and to read one [expectation](#expectation) alone, or after the ones before it.

### Reviewer

The [actor](#actor) that reads and approves work it did not write.

### Risk

A failure scenario a test can check. It lands on one [part](#part) or [concern](#concern), and is weighed by how likely it is and by the quality it breaks.

### Root

The folder where the path of each id starts.

### Run

What purba does from the command it reads to the exit code it sets.

### Shortlist

The crates that pass the checks for one need of a [part](#part) not built yet, each with the [relief](#relief) it needs to join. The design in depth of the part starts from it.

### Significance

The property that routes a change to the code owner. A change is architecturally significant if and only if it adds or changes a [record](#record).

### Slot

Where a [piece](#piece) sits in a [test](#test) or a fixture: on the `def`, in a typed default, in the body, as a value of another piece, at the module's level, bound to a name, or in the bases of a class. A `# purba:` comment sits above a test's first decorator, or above its `def` when it has none, or above the first statement of the module other than its docstring.

### Stand-in

A value that a test gives the code under test in place of a real one, such as a mock or a stub.

### Stem

The [actor](#actor) that arrives at a [location](#location) it does not know yet. An actor returns to the stem at every location it does not know.

### Stock

An [input](#input) whose state lives outside the process of a [case](#case) and outside the case's temporary directory, such as a shared database file.

### Strict check

A rule that judges one of a [tester's](#tester) tests and gives a verdict of violation, clean or unknown. Its name is its breach, in kebab case, such as `computed-expected`. A [gate](#gate) judges a contributor's change instead.

### Suppression

A [tester's](#tester) comment that names one [strict check](#strict-check) and gives a reason, such as `# purba: suppress[computed-expected] <reason>`. It sits above a test or at the top of a module. purba shows each suppressed verdict as a warning.

### Tag

A word that a [test](#test) carries in a comment, `# purba: tag[<word>]`, so that a [query](#query) can pick it. The [project's file](#projects-file) registers each tag with its meaning.

### Technical writer

The [actor](#actor) that writes purba's documentation for a [reader](#reader) outside the work.

### Test

A function at the top level of a [test file](#test-file), whose name starts with `test`, as import binds it, that carries only purba's own decorators, under purba's own names, and whose defaults name the fixture of each of its [inputs](#input), or whose cases name each input. It returns nothing, and is not a generator. A [suppression](#suppression) lets a function that breaks a check of the [practice tier](#practice-tier) run as a test. purba calls it to try to disprove a behaviour.

### Test critique

A read of a change's tests, by a context that did not write them, before the code is pushed. It looks for a behaviour that no test checks, a repeat, a test in the wrong [layer](#layer), and a test that fails for the wrong reason. It leaves its findings as a comment on the [pull request](#pull-request).

### Test file

A `.py` file whose name matches a pattern of `test-files`. Without `test-files`, the pattern is `test_*.py`.

### Tester

The [actor](#actor) that runs purba against its own code.

### Time limit

How long one process of a [case](#case), one call of a [stock](#stock) that cases share, the import of a library in a [holder](#holder), or the load or the end of a module, may run before purba stops it. The [dial](#dial) `timeout` sets the limit.

### Toolsmith

The [actor](#actor) that builds and configures purba's tooling.

### Triage

What an [issue](#issue) gets when it is filed: one label that says how it is resolved, and the issues that block it.

### Unpublished comment

A comment that stays in the tree, read only by somebody who opens the file. It is written only when the information belongs in no other [location](#location).

### Unreached test

A selected test that the [run](#run) never reached, because an [interrupt](#interrupt) stopped the run first. It has no [outcome](#outcome).

### Waiver

A decision that lets one crate in despite the failures it names, and says why.

### Walking skeleton

purba's first working code: a small version of every [part](#part), joined so that one [run](#run) goes through each of them. The later design of each part grows from this code, and does not replace it.

### Worker

The code in a [zygote](#zygote) that loads a module, and runs the steps of each test in the processes that the zygote forks.

### Zygote

The process that a [holder](#holder), or purba itself, forks for one module of a [run](#run). It loads the module once, and forks a process for each [test](#test) of that module. When that load leaves a Python thread alive, a file descriptor, a shared mapping or a process, a second zygote that loads nothing takes its place.
