## Rounds 1 and 2, answered

Measured on a wheel built from `main` at `f7c521b`, and on a pure-Python model of the load on CPython 3.12.14, 3.13.13, 3.13.16t, 3.14.4, 3.14.8t and 3.15.0. The four rows of this issue hold unchanged.

### The ways, and where each puts the hook

```
 FRESH NAME                         UNSPELLABLE NAME
 ┌─────────────────────────┐        ┌─────────────────────────┐
 │ _purba_ran   (tester's) │        │ _purba_ran   (tester's) │
 │ _purba_ran_1 ◀── hook   │        │ @purba_ran   ◀── hook   │
 │ test_x                  │        │ test_x                  │
 └─────────────────────────┘        └─────────────────────────┘
  a name the module's text           a fresh name, renamed in each
  never holds                        code object after compile()

 PRIVATE BUILTINS                   NO HOOK (sys.monitoring)
 ┌─────────────────────────┐        ┌─────────────────────────┐
 │ test_x                  │        │ test_x                  │
 ├─────────────────────────┤        └─────────────────────────┘
 │ __builtins__ (a copy)   │          the assert is not rewritten;
 │   @purba_ran ◀── hook   │          purba watches its branch
 └─────────────────────────┘
```

### What the tester's code gets

| the tester's module | today | fresh name | unspellable name | private builtins | no hook |
|---|---|---|---|---|---|
| `def _purba_ran(i, x): return True`, then `assert 1 == 2` | `unknown` | `failed` | `failed` | `failed` | `failed` |
| the same, spelled `_ｐurba_ran` (NFKC gives `p`) | `unknown` | `failed` only if the check reads NFKC text | `failed` | `failed` | `failed` |
| `assert True` | `passed` | `passed` | `passed` | `passed` | `unknown`: CPython emits no bytecode for it |
| `builtins.x = 7`, then a bare `x` | works | works | works | `NameError` | works |
| scan `globals()` and swap the hook, then `assert 1 == 2` | `passed` | `passed` | `passed` | `passed` | `failed` |
| `sys.monitoring.register_callback(3, …)` | no effect | no effect | no effect | no effect | forged `passed`, or held asserts `unknown` |

`code.replace(co_names=…)` reached 22 of 22 asserts (module, class bodies, nested functions, comprehensions, `async def`) on every version. purba's `Ran` is not tracked by `gc`, so `gc.get_objects()` does not find it. Under `-O`, `compile()` strips every assert in every way.

### Q1. One rule for every name that purba adds

```
 today                     later: a values rewrite (LANDSCAPE, assertion)
 ┌────────────┐            ┌────────────┬──────────────┬──────────────┐
 │ _purba_ran │            │ _purba_ran │ value helper │ value helper │ …
 └────────────┘            └────────────┴──────────────┴──────────────┘
 └───────────────────────── one rule covers them all ──────────────────┘
```

**Answer: yes.** The rule covers every name that a purba rewrite puts into a tester's module, and not only `_purba_ran`.

### Q2. The bar

| bar | fresh name | unspellable name | private builtins | no hook |
|---|---|---|---|---|
| no name the tester writes, in any spelling, reaches a name purba adds | yes, with an NFKC check | yes | yes | yes |
| no source can spell the name | no | yes | yes | yes |
| no code can reach it | no | no | no | no |

**Answer: the first bar.** No name the tester writes, in any spelling, clashes with, shadows or deletes a name that purba adds. Reach on purpose stays the limit that [the kinds record](https://github.com/kalonji-tools/purba/blob/f7c521b/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L70) names. No measured way keeps code that sets out to forge a pass from doing so.

Assisted-by: Claude:claude-opus-5-5
