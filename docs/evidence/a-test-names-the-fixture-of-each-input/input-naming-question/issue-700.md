## Question

**What does a tester write to name an input and its role, so that a test's signature reads at a glance?**

## Facts

- [The record of #690](https://github.com/kalonji-tools/purba/blob/c14af32/docs/decisions/a-test-names-two-values-of-one-type-by-two-roles.md#decision-outcome), on its pull request, names two values of one type by two roles. Each role has its own fixture, and one generic fixture draws a reagent for every role:

```python
SourceDb = NewType("SourceDb", Database)
TargetDb = NewType("TargetDb", Database)

@fixture
def source() -> SourceDb: ...

@fixture
def target() -> TargetDb: ...

@fixture
def tx[D: Database](db: D) -> Tx[D]: ...

def test_copy(src: Tx[SourceDb], dst: Tx[TargetDb]) -> None: ...
```

- [The person's review](https://github.com/kalonji-tools/purba/pull/698#discussion_r4399657152) accepts it for now: "this fails at readability. took me a moment to realize that src and dst were correlated with tx target and source."
- [The landscape](https://github.com/kalonji-tools/purba/blob/dbe207a/LANDSCAPE.md?plain=1#L14-L22) ranks no quality for how a test reads. Legible result is about what failed and why.
- [purba's public surface starts empty](https://github.com/kalonji-tools/purba/blob/dbe207a/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome), so `@fixture` is a sketch.
- The syntax must stay legal Python on 3.12, and a type checker must accept it.

## Decide

Prototype each syntax that [How do Python test and dependency-injection tools let a test name its inputs, their roles and their lifetimes?](https://github.com/kalonji-tools/purba/issues/699) finds, on the test of a copy above. Then choose one, or keep the syntax of #690.

This issue belongs to no map.

Assisted-by: Claude:claude-opus-5-5

