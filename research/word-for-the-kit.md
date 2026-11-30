# Which word testing tools use for the set of names that a test imports, and what "kit" means in testing

This file answers [#1337](https://github.com/kalonji-tools/purba/issues/1337).
It is never merged.

## Answer

No surveyed tool uses the bare word "kit" for the set of names that a test imports from it.
In the documentation of seven of the ten tools, a search found no line with "kit", "testkit", "test kit" or "toolkit" (k01).
Akka is the exception. Its `TestKit` class "contains a collection of tools", and a test extends it. In Akka's typed API, a test creates an instance of `ActorTestKit`.

The most frequent word for the set is "API". pytest, unittest, JUnit and Testing Library use it.
pytest's API reference also holds hooks for plugins, so its "API" is wider than the names that a test imports.
The other words are specific to one or two tools.
unittest and Akka say "tools". Testing Library says "utilities". GoogleTest says "facilities". Go says "support". RSpec says "DSL". Hamcrest says "a library of matchers".
Most tools also call themselves a "framework". That word names the whole tool, not the set that a test imports.

No surveyed tool has one noun for one name of the set.
Each tool names the kind of the name: an annotation (JUnit), a matcher (Hamcrest, RSpec, GoogleTest, Playwright), a macro (GoogleTest), a query (Testing Library), a method (Go, Akka, RSpec), a function (pytest, Playwright), a mark or a fixture (pytest), a decorator (unittest).
pytest once calls them "names" in general: "all its names should now be imported from `pytest` directly".
In the surveyed documentation, "piece" occurs only in phrases such as "a piece of code", never as the word for one name (k03).

Most tools put the set in one module. Two tools split it.
pytest, unittest, Go, Hamcrest, GoogleTest, Playwright and Akka each hold the core set in one module, package, header or class.
The Testing Library packages, "with a few exceptions", re-export the full core API.
JUnit keeps its core annotations in one package, and its parameterized tests in a second module. RSpec keeps `describe` in one module and its matchers in a second gem.

In testing, "kit" and "testkit" name other things:

- a class that a test extends, or a module of test helpers for one kind of code: Akka `TestKit`, Akka.NET `TestKit`, Cats Effect `testkit`;
- a tool that tests another tool: the JUnit Platform Test Kit tests a test engine, and the Gradle TestKit tests Gradle plugins and build logic;
- a conformance suite: a Technology Compatibility Kit (TCK) is "a set of tools and tests" that checks an implementation against a specification. Neo4j's `testkit` repository holds the conformance tests of its drivers;
- a hardware test product: the Windows Hardware Lab Kit "provides a test framework" for drivers and systems;
- a medical product: an FDA page lists home COVID-19 tests with product names that end in "Test Kit";
- a product name: pytest plugins named `pytest-testkit`, `pytest-toolkit`, `pytest-api-kit` and `pytest-django-admin-kit`.

Microsoft's documentation expands "SDK" to "Software Development Kit".
The person decides the word. This file gives only the evidence.

The tiers: [A] a probe in this file ran it, or a line of code or documentation at the cited version says it. [B] a primary source says it, but no line was pinned. [C] not established. A claim marked "judgment" is my reading, not a measurement.

### The tools, side by side

| tool | language | version read | word for the set | word for one name | one module holds the set? |
|---|---|---|---|---|---|
| pytest | Python | 9.2.0 | "API", "public API"; the tool is a "framework" | by kind: function, mark or marker, fixture, helper; "names" in general | yes: `pytest` |
| unittest | Python | CPython v3.14.10 | "a rich set of tools", "the API of unittest"; the tool is a "framework" | tool, assert method, decorator | yes: `unittest`; `unittest.mock` is a second module |
| JUnit Jupiter | Java | r6.1.3 | "JUnit Jupiter API", "programming model" | annotation, assertion method | partly: core annotations in `org.junit.jupiter.api`, "unless otherwise stated" |
| Akka | Scala, Java | v2.11.0 | "testkit"; `TestKit` "contains a collection of tools" | tool, method | yes: the class `TestKit` in the module `akka-testkit` |
| Testing Library | JavaScript | dom v10.4.2, docs at a commit | "core API", "utilities", "family of packages" | query, utility | yes, per package: most re-export the full core API, "with a few exceptions" |
| Go `testing` | Go | go1.27.4 | "support"; "Package testing" | method (of `T`), type | yes: `testing`; helpers sit in other packages |
| Hamcrest | Java | v3.0 | "a library of matchers" | matcher | yes: the class `org.hamcrest.Matchers` |
| RSpec | Ruby | rspec-core-v3.13.7 | "DSL"; "matchers" for expectations | method, matcher | no: `RSpec::Core::DSL` and `RSpec::Matchers` |
| GoogleTest | C++ | v1.18.0 | "facilities"; "assertion macros" | macro, matcher, action | yes: `gtest/gtest.h`; mocks in `gmock/gmock.h` |
| Playwright Test | JavaScript, TypeScript | v1.65.1 | a `test` function and an `expect` function; the tool is a "test framework" | function, fixture, matcher | yes: `@playwright/test` |

### The other meanings of "kit" in testing

| name | what the kit is | what a test does with it | evidence |
|---|---|---|---|
| Akka `TestKit` (Scala, Java) | a module `akka-testkit`, and a class in it that "contains a collection of tools" | extends the class, or creates an `ActorTestKit` | §4 [A] |
| Akka.NET `TestKit` (C#) | a module `Akka.TestKit`; the same text as Akka | uses the class `TestKit` | §11 [A] |
| Cats Effect `testkit` (Scala) | a project with `TestContext`, generators for `IO`, "and a few other things" | imports from it | §11 [A] |
| JUnit Platform Test Kit (Java) | an artifact that runs a test plan on one `TestEngine` and checks the results | tests a test engine | §11 [A] |
| Gradle TestKit (JVM) | a library that runs real builds in a temporary project | tests Gradle plugins and build logic | §11 [A] |
| Technology Compatibility Kit, TCK (Jakarta EE) | "a set of tools and tests" that checks an implementation against a specification | an implementation runs it | §11 [A] |
| Neo4j `testkit` | a repository of "Drivers integration/conformance tests" | a driver is tested against it (judgment) | §11 [A] |
| Windows Hardware Lab Kit, HLK | a product that "provides a test framework" for drivers and systems | a vendor runs it for the Windows Hardware Compatibility Program | §11 [A] |
| medical test kit | a product for a test at home, for example a COVID-19 test | not software | §11, k02 [A] |
| `pytest-testkit`, `pytest-toolkit`, `pytest-api-kit`, `pytest-django-admin-kit` | third-party pytest plugins | installs them | §11 [A] |
| SDK, "Software Development Kit" | a kit for developers of one platform, such as the Windows SDK and the Windows Driver Kit | not a test tool | §11 [A] |

## 1. pytest

pytest 9.2.0, read at tag `9.2.0`.

- The set is the "API". The reference page opens: "API Reference … This page contains the full reference to pytest's API." ([reference.rst L5-L8](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L5-L8)) [A].
- The page groups the names by kind: "Functions", "Marks", "Fixtures", "Hooks", "Objects" ([L54](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L54), [L164](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L164), [L330](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L330), [L660](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L660), [L948](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L948)) [A]. Hooks serve plugins, not tests. So pytest's "API" is wider than the names that a test imports (judgment).
- One module holds the names: "The ``pytest.collect`` module is no longer part of the public API, all its names should now be imported from ``pytest`` directly instead." ([deprecations.rst L1030-L1031](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/deprecations.rst?plain=1#L1030-L1031)) [A]. The module `pytest` re-exports from `_pytest` and lists the names in `__all__` ([\_\_init\_\_.py L102](https://github.com/pytest-dev/pytest/blob/9.2.0/src/pytest/__init__.py#L102)) [A].
- One name has the word of its kind. `pytest.mark` is a "helper", and each mark is a "marker": "By using the ``pytest.mark`` helper you can easily set metadata on your test functions. You can find the full list of builtin markers …" ([mark.rst L6-L7](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/mark.rst?plain=1#L6-L7)) [A].
- The tool is a "framework": "The ``pytest`` framework makes it easy to write small tests" ([README.rst L46](https://github.com/pytest-dev/pytest/blob/9.2.0/README.rst?plain=1#L46)) [A].

## 2. unittest

CPython's `unittest`, read at tag `v3.14.10`.

- The tool is a "framework": ":mod:`!unittest` --- Unit testing framework" ([unittest.rst L1](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L1)) [A].
- The set is "a rich set of tools": "The :mod:`!unittest` module provides a rich set of tools for constructing and running tests. This section demonstrates that a small subset of the tools suffice …" ([L84-L86](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L84-L86)) [A].
- The reference section calls the set "the API": "This section describes in depth the API of :mod:`!unittest`." ([L712](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L712)) [A].
- One name has the word of its kind: "assert methods" ([L843](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L843)) and "the :deco:`skip` :term:`decorator`" ([L538](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L538)) [A].
- A test extends a class of the set: "unittest provides a base class, :class:`TestCase`, which may be used to create new test cases." ([L35-L37](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.rst?plain=1#L35-L37)) [A]. This is the shape of Akka's `TestKit` (§4), with no "kit" in the name.
- One package holds the set: `unittest/__init__.py` lists it in `__all__` ([\_\_init\_\_.py L47](https://github.com/python/cpython/blob/v3.14.10/Lib/unittest/__init__.py#L47)) [A]. `unittest.mock` "is a library for testing in Python" in a module of its own ([unittest.mock.rst L16](https://github.com/python/cpython/blob/v3.14.10/Doc/library/unittest.mock.rst?plain=1#L16)) [A].

## 3. JUnit Jupiter

JUnit 6.1.3, read at tag `r6.1.3`. The issue names JUnit 5. The latest release is 6.1.3, and the Jupiter API keeps its name.

- The set is the "JUnit Jupiter API", the name of a module: "`junit-jupiter-api`:: JUnit Jupiter API for writing tests and extensions." ([appendix.adoc L96-L97](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/appendix.adoc?plain=1#L96-L97)) [A].
- The overview calls it a "programming model": "**JUnit Jupiter** is the combination of the programming model and extension model for writing JUnit tests and extensions." ([overview.adoc L34-L35](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/overview.adoc?plain=1#L34-L35)) [A].
- One name is an "annotation", and one package holds the core annotations: "JUnit Jupiter supports the following annotations for configuring tests and extending the framework. Unless otherwise stated, all core annotations are located in the `{api-package}` package in the `junit-jupiter-api` module." ([annotations.adoc L3-L7](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/annotations.adoc?plain=1#L3-L7)) [A]. `{api-package}` is `org.junit.jupiter.api` ([antora.yml L137](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/antora.yml#L137)) [A].
- Another name is an "assertion method", and one class holds them: "All JUnit Jupiter assertions are `static` methods in the `{Assertions}` class." ([assertions.adoc L3-L5](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/assertions.adoc?plain=1#L3-L5)) [A].
- Parameterized tests come from a second module: "`junit-jupiter-params`:: Support for … in JUnit Jupiter." ([appendix.adoc L100-L101](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/appendix.adoc?plain=1#L100-L101)) [A]. So no single module holds every name that a test imports (judgment from the two lines).
- JUnit uses "Test Kit" only for the JUnit Platform Test Kit, which tests a test engine (§11) (k01) [A].

## 4. Akka TestKit

Akka 2.11.0, read at tag `v2.11.0` of `akka/akka-core`, the new name of `akka/akka`.

- The set is a module: "Akka comes with a dedicated module `akka-testkit` for supporting tests." ([testing.md L33](https://github.com/akka/akka-core/blob/v2.11.0/akka-docs/src/main/paradox/testing.md?plain=1#L33)) [A].
- The set is also one class that holds tools: "The `TestKit` class contains a collection of tools which makes this common task easy." ([testing.md L50-L51](https://github.com/akka/akka-core/blob/v2.11.0/akka-docs/src/main/paradox/testing.md?plain=1#L50-L51)) [A].
- A test extends the class, and one name is a method: "Test kit for testing actors. Inheriting from this class enables reception of replies from actors, which are queued by an internal actor and can be examined using the `expectMsg...` methods." The example is `class Test extends TestKit(ActorSystem())` ([TestKit.scala L911-L917](https://github.com/akka/akka-core/blob/v2.11.0/akka-testkit/src/main/scala/akka/testkit/TestKit.scala#L911-L917)) [A].
- In the typed API, a test creates an instance: "Tests create an instance of @apidoc[ActorTestKit]. This provides access to: …" ([typed/testing-async.md L22](https://github.com/akka/akka-core/blob/v2.11.0/akka-docs/src/main/paradox/typed/testing-async.md?plain=1#L22)) [A].
- Akka's "testkit" is a set of tools to test one kind of code, actors (judgment). The words "kit" and "testkit" occur on 102 lines of `testing.md` (k01) [A].

## 5. Testing Library

The docs repository has no release tags. I read it at commit `7c49d046`, the head of `main` on 2026-11-30. I read `@testing-library/dom` at tag `v10.4.2`.

- The project is a "family of packages": "The `@testing-library` family of packages helps you test UI components in a user-centric way." ([intro.mdx L7-L8](https://github.com/testing-library/testing-library-docs/blob/7c49d046b100e657c64bae78270a5813c1c02eb6/docs/intro.mdx?plain=1#L7-L8)) [A].
- The set is "utilities": "The core library, `DOM Testing Library`, is a light-weight solution for testing web pages … The main utilities it provides involve querying the DOM for nodes …" ([intro.mdx L22-L25](https://github.com/testing-library/testing-library-docs/blob/7c49d046b100e657c64bae78270a5813c1c02eb6/docs/intro.mdx?plain=1#L22-L25)) [A]. The package description says the same: "Simple and complete DOM testing utilities that encourage good testing practices." ([package.json L4](https://github.com/testing-library/dom-testing-library/blob/v10.4.2/package.json#L4)) [A].
- The set is also the "core API", and each package re-exports it: "DOM Testing Library is the "core API" of the Testing Library family … The other libraries (with a few exceptions) re-export the full DOM Testing Library API, with additional methods …" ([api.mdx L6-L8](https://github.com/testing-library/testing-library-docs/blob/7c49d046b100e657c64bae78270a5813c1c02eb6/docs/dom-testing-library/api.mdx?plain=1#L6-L8)) [A]. The core module re-exports its parts in one file ([index.js L5-L27](https://github.com/testing-library/dom-testing-library/blob/v10.4.2/src/index.js#L5-L27)) [A].
- One name is a "query": "Queries are the methods that Testing Library gives you to find elements on the page." ([about.mdx L11](https://github.com/testing-library/testing-library-docs/blob/7c49d046b100e657c64bae78270a5813c1c02eb6/docs/queries/about.mdx?plain=1#L11)) [A].
- It says it is not a framework: "What this library is not: 1. A test runner or framework" ([intro.mdx L35-L37](https://github.com/testing-library/testing-library-docs/blob/7c49d046b100e657c64bae78270a5813c1c02eb6/docs/intro.mdx?plain=1#L35-L37)) [A].
- The only "kit" in these docs is SvelteKit, the name of a web framework (k01) [A].

## 6. Go `testing`

Go 1.27.4, read at tag `go1.27.4`.

- The set is a package that gives "support": "Package testing provides support for automated testing of Go packages. It is intended to be used in concert with the "go test" command …" ([testing.go L5-L6](https://github.com/golang/go/blob/go1.27.4/src/testing/testing.go#L5-L6)) [A].
- A test imports no decorator. It receives a value of a type, and one name is a method of that type: "Within these functions, use [T.Error], [T.Fail] or related methods to signal failure." ([L14](https://github.com/golang/go/blob/go1.27.4/src/testing/testing.go#L14)); "T is a type passed to Test functions to manage test state and support formatted test logs." ([L1009](https://github.com/golang/go/blob/go1.27.4/src/testing/testing.go#L1009)) [A].
- Helpers sit in other packages. `src/testing` at this tag holds the directories `cryptotest fstest internal iotest quick slogtest synctest` (`gh api 'repos/golang/go/contents/src/testing?ref=go1.27.4'`) [A]. `net/http/httptest` calls its set "utilities": "Package httptest provides utilities for HTTP testing." ([httptest.go L5](https://github.com/golang/go/blob/go1.27.4/src/net/http/httptest/httptest.go#L5)) [A].

## 7. Hamcrest

Java Hamcrest 3.0, read at tag `v3.0`. It is the latest release, from 2024-08-01. The repository is not archived, and its last push was 2025-02-24.

- The set is "a library of matchers": "Hamcrest is a library of matchers, which can be combined in to create flexible expressions of intent in tests." ([README.md L12](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/README.md?plain=1#L12)) [A]. Also: "Hamcrest comes with a library of useful matchers." ([tutorial.md L48](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/docs/tutorial.md?plain=1#L48)) [A].
- The tool is a "framework": "Hamcrest is a framework for writing matcher objects allowing 'match' rules to be defined declaratively." ([tutorial.md L10](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/docs/tutorial.md?plain=1#L10)) [A].
- One name is a "matcher", and one class holds the set: `import static org.hamcrest.Matchers.*;` ([tutorial.md L20](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/docs/tutorial.md?plain=1#L20)), `public class Matchers {` ([Matchers.java L11](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/hamcrest/src/main/java/org/hamcrest/Matchers.java#L11)) [A].

## 8. RSpec

RSpec, read at tag `rspec-core-v3.13.7` of the monorepo `rspec/rspec`, commit `44d40ee3`. I read rspec-expectations at the same commit.

- The set that declares tests is a "DSL": "DSL defines methods to group examples, most notably `describe`, and exposes them as class methods of {RSpec}." ([dsl.rb L3-L4](https://github.com/rspec/rspec/blob/rspec-core-v3.13.7/rspec-core/lib/rspec/core/dsl.rb#L3-L4)), in `module DSL` ([L25](https://github.com/rspec/rspec/blob/rspec-core-v3.13.7/rspec-core/lib/rspec/core/dsl.rb#L25)) [A]. One name is a "method".
- The set that checks results is "matchers", in a second module: "RSpec::Matchers provides a number of useful matchers we use to define expectations." ([matchers.rb L19-L20](https://github.com/rspec/rspec/blob/rspec-core-v3.13.7/rspec-expectations/lib/rspec/matchers.rb#L19-L20)) [A]. The README has a section "Built-in matchers" ([README.md L79](https://github.com/rspec/rspec/blob/rspec-core-v3.13.7/rspec-expectations/README.md?plain=1#L79)) [A].
- rspec-core describes itself as "the structure for writing executable examples" ([README.md L3-L5](https://github.com/rspec/rspec/blob/rspec-core-v3.13.7/rspec-core/README.md?plain=1#L3-L5)) [A].

## 9. GoogleTest

GoogleTest 1.18.0, read at tag `v1.18.0`.

- The set is "facilities", in one header: "This page lists the facilities provided by GoogleTest for writing test programs. To use them, add `#include <gtest/gtest.h>`." ([testing.md L5-L6](https://github.com/google/googletest/blob/v1.18.0/docs/reference/testing.md?plain=1#L5-L6)) [A].
- One name is a "macro": "This page lists the assertion macros provided by GoogleTest for verifying code behavior. To use them, add `#include <gtest/gtest.h>`." ([assertions.md L3-L4](https://github.com/google/googletest/blob/v1.18.0/docs/reference/assertions.md?plain=1#L3-L4)) [A].
- Mocks are "facilities" in a second header: "… add `#include <gmock/gmock.h>`." ([mocking.md L3-L4](https://github.com/google/googletest/blob/v1.18.0/docs/reference/mocking.md?plain=1#L3-L4)) [A]. Other names are a "matcher" ([matchers.md L5](https://github.com/google/googletest/blob/v1.18.0/docs/reference/matchers.md?plain=1#L5)) and an "action" in "the `::testing` namespace" ([actions.md L3-L5](https://github.com/google/googletest/blob/v1.18.0/docs/reference/actions.md?plain=1#L3-L5)) [A].
- The tool is a "test framework": "Welcome to **GoogleTest**, Google's C++ test framework!" ([README.md L28](https://github.com/google/googletest/blob/v1.18.0/README.md?plain=1#L28)) [A].

## 10. Playwright Test

Playwright 1.65.1, read at tag `v1.65.1`.

- The set is two functions from one module: "Playwright Test provides a `test` function to declare tests and `expect` function to write assertions." and `import { test, expect } from '@playwright/test';` ([class-test.md L5-L8](https://github.com/microsoft/playwright/blob/v1.65.1/docs/src/test-api/class-test.md?plain=1#L5-L8)) [A].
- The tool is a "test framework": "Playwright Test is an end-to-end test framework for modern web apps. It bundles test runner, assertions, isolation, parallelization and rich tooling." ([intro-js.md L8](https://github.com/microsoft/playwright/blob/v1.65.1/docs/src/intro-js.md?plain=1#L8)) [A].
- One name in `expect` is a "matcher": "To make an assertion, call `expect(value)` and choose a matcher that reflects the expectation." ([test-assertions-js.md L8](https://github.com/microsoft/playwright/blob/v1.65.1/docs/src/test-assertions-js.md?plain=1#L8)) [A]. A test asks for a "fixture" by name ([test-fixtures-js.md L8](https://github.com/microsoft/playwright/blob/v1.65.1/docs/src/test-fixtures-js.md?plain=1#L8)) [A].
- Playwright uses "Library" for the browser API, not for the test set: "Playwright Library provides unified APIs for launching and interacting with browsers, while Playwright Test provides all this plus a fully managed end-to-end Test Runner" ([library-js.md L8](https://github.com/microsoft/playwright/blob/v1.65.1/docs/src/library-js.md?plain=1#L8)) [A].

## 11. The other meanings of "kit" in testing

- **Akka.NET.** "Akka.Net comes with a dedicated module `Akka.TestKit` for supporting tests at different levels." and "The `TestKit` class contains a collection of tools which makes this common task easy." ([testing-actor-systems.md L11](https://github.com/akkadotnet/akka.net/blob/1.5.76/docs/articles/actors/testing-actor-systems.md?plain=1#L11), [L19](https://github.com/akkadotnet/akka.net/blob/1.5.76/docs/articles/actors/testing-actor-systems.md?plain=1#L19)) [A]. The text is the text of Akka (§4), so the sense came with the port (judgment).
- **Cats Effect.** "You may also find some utility in the **testkit** and **kernel-testkit** projects, which contain `TestContext`, generators for `IO`, and a few other things" ([README.md L45](https://github.com/typelevel/cats-effect/blob/v3.7.1/README.md?plain=1#L45)) [A]. `TestControl` needs the `cats-effect-testkit` dependency ([test-runtime.md L28](https://github.com/typelevel/cats-effect/blob/v3.7.1/docs/core/test-runtime.md?plain=1#L28)) [A].
- **JUnit Platform Test Kit.** "The `junit-platform-testkit` artifact provides support for executing a test plan on the JUnit Platform and then verifying the expected results. This support is currently limited to the execution of a single `TestEngine`" ([testkit.adoc L1-L5](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/advanced-topics/testkit.adoc?plain=1#L1-L5)) [A]. Here the kit tests a test tool, not the code of a project.
- **Gradle TestKit.** "The Gradle TestKit helps you functionally test Gradle plugins and build logic by executing real builds in an isolated temp project and asserting on their results. You'll typically pair TestKit with a test framework (JUnit or Spock) …" ([test_kit.adoc L18-L19](https://github.com/gradle/gradle/blob/v9.9.3/platforms/documentation/docs/src/docs/userguide/reference/plugin-development/test_kit.adoc?plain=1#L18-L19)) [A]. Gradle separates the kit from the test framework.
- **Technology Compatibility Kit.** "A TCK is a set of tools and tests used to verify that a vendor's compatible implementation of a Jakarta EE technology conforms to the applicable specification." ([intro.adoc L85-L87](https://github.com/jakartaee/rest/blob/4.0.0-RELEASE/jaxrs-tck/docs/userguide/src/main/jbake/content/intro.adoc?plain=1#L85-L87)); "Technology Compatibility Kit (TCK)" ([L119](https://github.com/jakartaee/rest/blob/4.0.0-RELEASE/jaxrs-tck/docs/userguide/src/main/jbake/content/intro.adoc?plain=1#L119)) [A]. A TCK holds tests. A project does not write tests with it.
- **Neo4j testkit.** The repository `neo4j-drivers/testkit` opens "# Neo4j drivers integration/conformance tests" ([README.md L1](https://github.com/neo4j-drivers/testkit/blob/f8c6a070bdab6cabbd748151fac4db8df6ae46df/README.md?plain=1#L1)) [A]. Like a TCK, it is a suite that other code runs.
- **Windows Hardware Lab Kit.** "The Windows Hardware Lab Kit provides a test framework to build a test environment, automate driver and system testing, and create a submission package …" ([testing-Bluetooth-main.md L12](https://github.com/MicrosoftDocs/windows-driver-docs/blob/7fd40adfd95e9728b95fa7df5230267157509d88/windows-driver-docs-pr/bluetooth/testing-Bluetooth-main.md?plain=1#L12)) [A]. This kit calls itself a "test framework".
- **Medical test kit.** The FDA page of home COVID-19 tests lists products named "Genabio COVID-19 Rapid Self-Test Kit", "CVS Health At Home COVID-19 Test Kit" and "Walgreens At-Home COVID-19 Test Kit" (k02) [A]. Each match of "test kit" on the page is part of a product name (k02) [A].
- **pytest plugin names.** pytest's plugin list holds `pytest-api-kit`, `pytest-django-admin-kit` ("A pytest toolkit for writing conscious tests against the Django admin."), `pytest-testkit` and `pytest-toolkit` ("Useful utils for testing") ([plugin_list.rst L127](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/plugin_list.rst?plain=1#L127), [L539](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/plugin_list.rst?plain=1#L539), [L1959](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/plugin_list.rst?plain=1#L1959), [L2031](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/plugin_list.rst?plain=1#L2031)) [A]. A PyPI search for "kit" would find more. I did not run one [C].
- **SDK.** "The Windows Software Development Kit (SDK) was also refreshed" ([wdk-known-issues.md L175](https://github.com/MicrosoftDocs/windows-driver-docs/blob/7fd40adfd95e9728b95fa7df5230267157509d88/windows-driver-docs-pr/wdk-known-issues.md?plain=1#L175)) [A]. Microsoft also ships a "Windows Driver Kit (WDK)" ([L13](https://github.com/MicrosoftDocs/windows-driver-docs/blob/7fd40adfd95e9728b95fa7df5230267157509d88/windows-driver-docs-pr/wdk-known-issues.md?plain=1#L13)) [A]. In both, "kit" is a set of tools for a developer of one platform.

### What the senses share (judgment)

Every "testkit" above, except Neo4j's, is a set of tools to test one kind of thing: actors, effects, a test engine, a Gradle build.
Every "compatibility kit" above is a set of tests that other code runs.
purba's "kit" is the first kind: the set that a test of any Python code imports.
The nearest sense is Akka's. The farthest is the TCK's, where a kit holds the tests.

## 12. The words, with the sense each would give purba (judgment)

Each row shows a word, the tools whose own documentation uses it for the set, and one sentence in purba's voice.
The person decides. The sentences show only how each word reads.

| word | tools that use it for the set | what else it names in testing | one sentence with it |
|---|---|---|---|
| kit | none bare; Akka as "testkit" | a TCK, a Test Kit for a tool, a medical test kit | "`purba.tag` is a piece of the kit." |
| testkit | Akka, Akka.NET, Cats Effect | the JUnit Platform Test Kit, Gradle TestKit, Neo4j testkit | "`purba.tag` is a piece of purba's testkit." |
| API | pytest, unittest, JUnit, Testing Library | in pytest, also the hooks for plugins | "`purba.tag` is a function of purba's API." |
| tools | unittest, Akka | the TCK: "a set of tools and tests" | "`purba.tag` is one of purba's test tools." |
| DSL | RSpec | nothing else in this survey | "`purba.tag` is a word of purba's DSL." |
| utilities | Testing Library, Go's `httptest` | nothing else in this survey | "`purba.tag` is one of purba's test utilities." |
| facilities | GoogleTest | nothing else in this survey | "`purba.tag` is one of purba's test facilities." |

No surveyed tool has a word for one name of the set across its kinds.
In the same files, "piece" occurs only in phrases such as "a piece of code" and "the central piece of Playwright's auto-waiting" (k03) [A].
So no surveyed tool uses "piece" for one name of its set (k03) [A].

## 13. What I could not establish, and what rests on judgment

- **The k01 and k03 counts answer only their own matchers.** k01 counts lines with "kit", "testkit", "test kit", "toolkit" or "tool kit" after a character that is not a letter, in the directories that Appendix A names. A doc outside those directories escapes it, and so does an identifier such as `ActorTestKit`, where a letter comes before "Test". A zero means "no line matched in those files", not "the project never uses the word" [A for the count, C for the project as a whole].
- **Ten tools are a sample.** I did not read Kotest, vitest, Catch2, xUnit.net, Swift Testing or Elixir's ExUnit. One of them may use "kit" for its set [C].
- **The medical sense rests on one page.** k02 read one FDA page on one day. The page shows brand names, not a definition of "test kit" [A for the names, C for a definition].
- **No dictionary was read.** merriam-webster.com refused the fetch with HTTP 403. So this file gives no general definition of "kit" [C].
- **The "testkit is a set of tools to test one kind of thing" reading is mine.** It rests on five sources: Akka (§4), and Akka.NET, Cats Effect, the JUnit Platform Test Kit and Gradle TestKit (§11) (judgment).
- **The Testing Library docs have no tag.** I pinned them at commit `7c49d046`. A later commit can move the lines.

## Appendix A. Commands

All ran on 2026-11-30.
`$S` is `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/00d25958-a299-4f8a-9edc-153c4e0d4c22/scratchpad`.
Each source went into its own new directory under `$S/research-1337-src/`.

| key | command |
|---|---|
| sources | `git clone -q --depth 1 --filter=blob:none --sparse --branch <tag> https://github.com/<repo>.git <dir>`, then `git sparse-checkout set --no-cone <paths>`; for CPython, Go, the Jakarta REST TCK, Neo4j testkit and Microsoft's driver docs, `gh api 'repos/<repo>/contents/<path>?ref=<tag or commit>' --jq .content \| base64 -d` |
| k01 | `bash $S/scripts-1337/kit-count.sh`: for each tool, `grep -rniIE '(^\|[^a-z])(test ?kit\|tool ?kit\|kit)s?([^a-z]\|$)' <docs> \| grep -v plugin_list.rst \| wc -l` |
| k03 | for the same tools, `grep -rniIE '(^\|[^a-z])pieces?([^a-z]\|$)' <docs> \| grep -v plugin_list.rst`; it read `hamcrest/docs` in full, with the bundled javadoc |
| k02 | `curl -sfL -A 'Mozilla/5.0 (research client)' -o page.html 'https://www.fda.gov/medical-devices/coronavirus-covid-19-and-medical-devices/home-otc-covid-19-diagnostic-tests'`, then `grep -o -i '[A-Za-z0-9 .-]\{0,50\}test kit[a-z]*' page.html \| sort \| uniq -c` |

### k01 output

```text
pytest             0  pytest/doc/en pytest/README.rst
unittest           0  cpython/unittest.rst cpython/unittest.mock.rst
junit             13  junit/documentation/modules/ROOT/pages
akka             102  akka/akka-docs/src/main/paradox/testing.md
testing-library    2  tldocs/docs dtl/README.md
go                 0  go/testing.go go/httptest.go
hamcrest           0  hamcrest/README.md hamcrest/docs/index.md hamcrest/docs/tutorial.md hamcrest/docs/distributables.md
rspec              0  rspec/rspec-core/README.md rspec/rspec-expectations/README.md rspec/rspec-core/lib/rspec/core/dsl.rb rspec/rspec-expectations/lib/rspec/matchers.rb
googletest         0  gtest/docs gtest/README.md
playwright         0  playwright/docs/src
```

The 13 JUnit lines: 10 on `advanced-topics/testkit.adoc`, the artifact `junit-platform-testkit` in `appendix.adoc` L82, and two links to the Test Kit page (`overview.adoc` L77, `engines.adoc` L148).
The two Testing Library lines name SvelteKit: `import {sveltekit} from '@sveltejs/kit/vite'` and `[sveltekit]: https://kit.svelte.dev/` (`svelte-testing-library/setup.mdx` L70, L134).
The pytest row leaves out `plugin_list.rst`, the list of third-party plugins (§11).

### k03 output

Lines per tool: pytest 0, unittest 0, JUnit 1, Akka 1, Testing Library 0, Go 0, Hamcrest 5, RSpec 0, GoogleTest 9, Playwright 5. Every line, cut to its first words:

```text
junit/.../writing-tests/exception-handling.adoc:173:assertion can be used when you want to verify that a particular piece of code does not
akka/.../testing.md:28:As with any piece of software, automated tests are a very important part of the
hamcrest/docs/javadoc/{1.3,2.0.0.0,2.1,2.2,3.0}/org/hamcrest/beans/HasPropertyWithValue.html: … generated within a piece of code under test
gtest/docs/gmock_for_dummies.md:653:lead to an "upper bound violated" error - this piece of code is not very useful!
gtest/docs/advanced.md:469:Note that if a piece of code throws an exception, we don't consider it "death"
gtest/docs/advanced.md:1061:*   You have a piece of code whose behavior is affected by one or more
gtest/docs/advanced.md:1550:we test that a piece of code generates an expected failure?
gtest/docs/gmock_cook_book.md:3092:In a **unit** test, it's best if you could isolate and test a piece of code in a
gtest/docs/reference/assertions.md:306:The following assertions verify that a piece of code throws, or does not throw,
gtest/docs/reference/assertions.md:309:Note that the piece of code under test can be a compound statement, for example:
gtest/docs/reference/assertions.md:531:The following assertions verify that a piece of code causes the process to
gtest/docs/reference/assertions.md:558:Note that the piece of code under test can be a compound statement, for example:
playwright/docs/src/test-components-js.md:38:- **It is framework-agnostic.** The only framework-specific piece is the gallery page …
playwright/docs/src/puppeteer-js.md:46:Locators are the central piece of Playwright's auto-waiting and retry-ability. …
playwright/docs/src/writing-tests-java.md:63:[Locators](./locators.md) are the central piece of Playwright's auto-waiting …
playwright/docs/src/locators.md:8:[Locator]s are the central piece of Playwright's auto-waiting and retry-ability. …
playwright/docs/src/api/class-locator.md:4:Locators are the central piece of Playwright's auto-waiting and retry-ability. …
```

### k02 output

```text
exit 0
117224 page.html
      1  CVS Health At Home COVID-19 Test Kit
      4 CVS Health At Home COVID-19 Test Kit
      4  Genabio COVID-19 Rapid Self-Test Kit
      2 Genabio COVID-19 Rapid Self-Test Kit
      4 Walgreens At-Home COVID-19 Test Kit
<time datetime="2026-02-23T00:00:00Z">02/23/2026</time>
```

## Appendix B. Versions

| project | tag or ref | commit |
|---|---|---|
| pytest-dev/pytest | `9.2.0` | `ae1d0ff57b8bd4252da9ade7353523ac0ac73281` |
| python/cpython | `v3.14.10` | `b703b2c5e704341d61e367b9b940b77ed11dded0` |
| junit-team/junit-framework | `r6.1.3` | `f59f60d2cebdf2224235d81f781b1f310cbc8138` |
| akka/akka-core | `v2.11.0` | `92065ca811cd3b730bee145e61ecd6a61a3c5601` |
| testing-library/dom-testing-library | `v10.4.2` | `6049cc0bc7cf2201625c476c95fa6299d0e2fa8b` |
| testing-library/testing-library-docs | `main` on 2026-11-30 | `7c49d046b100e657c64bae78270a5813c1c02eb6` |
| golang/go | `go1.27.4` | `7b2881024c95a11ddb86663a616340aa3a88b67f` |
| hamcrest/JavaHamcrest | `v3.0` | `68984b85e869df6a888fffcad87e4b676a8fc0ac` |
| rspec/rspec | `rspec-core-v3.13.7` | `44d40ee3a0d55c026d690e1a817d3a4c29989b9c` |
| google/googletest | `v1.18.0` | `063de7e9578f82b369302001269680b4b1553359` |
| microsoft/playwright | `v1.65.1` | `bbd948344ea9a60bf1e6f125c02ca99b2b51593b` |
| akkadotnet/akka.net | `1.5.76` | `fb85db5cbe98d17aec3a7a49f5908b6c74b2ab7b` |
| typelevel/cats-effect | `v3.7.1` | `eb0cc258fc732fc37f22f117c2e81d5554d67024` |
| gradle/gradle | `v9.9.3` | `0dd6ee0b627383856db81ba6635c3fc6718160ce` |
| jakartaee/rest | `4.0.0-RELEASE` | `08951a497c713bff50ff7133ea92c707f6e21614` |
| neo4j-drivers/testkit | `6.x` on 2026-11-30 | `f8c6a070bdab6cabbd748151fac4db8df6ae46df` |
| MicrosoftDocs/windows-driver-docs | `staging` on 2026-11-30 | `7fd40adfd95e9728b95fa7df5230267157509d88` |
