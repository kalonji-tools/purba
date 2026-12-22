## Resolved

**A case reaches an earlier state only through the acts that make it.**
A case that needs a user who is already stored names the step of a chain that stores the user.
Each case of a later step runs the acts and the assays of the earlier steps again, in its own process, inside one sample or checkpoint of each stock.
So a chain crosses a stock with no lifetime that two cases share, and every case stays independent of every other case.

```text
 case two_books of checked_out                       users_db, a stock
 ┌───────────────────────────────────────────────┐
 │ BUILD    draw a sample, or checkpoint          │   ◄ one for the whole case
 │ REPLAY   open_cart("ann")  + its assays        │   ◄ opened › ann
 │          add("BOOK-1", 2)  + its assays        │   ◄ added › two_books
 │ REACT    checkout()                            │   ◄ the act
 │ ASSAY    paid · lines                          │
 │ END      discard the sample, or restore        │
 └───────────────────────────────────────────────┘
```

### Decide

1. **A case seeds a state through a step of a chain.** `after(signed_up, "first")` gives the case `taken` a store that already holds `ann`, because the act `sign_up` stored it.
   ~~No cell of a case flows into a fixture.~~ Overruled for a plain fixture by [#1427](https://github.com/kalonji-tools/purba/issues/1427#issuecomment-7425214375): a case may set an input of a plain fixture, and never of a stock.
   A state that no act reaches, such as rows that an older version wrote, is a stock of its own, with a fixture of its own: `use(legacy_users_db)`.
   purba cannot tell whether an act reaches the state of such a stock.
2. **Each case of a later step replays the earlier steps.** In its own process, and inside the sample or the checkpoint of the case, purba runs the act of each earlier step, then that step's assays, then the act of the case.
   When a replayed assay or a replayed raise differs from what its step expects, the case is blocked, and purba names the step that diverged:

   ```text
    ⊘ two_books  blocked
        added › two_books diverged on replay
        items  expected 2
               reading  3
   ```

   When the earlier step fails on its own, the case is blocked, as in the prototype.
3. **A stock is restored or discarded after the last assay of the case.** [What may an assay read besides the product?](https://github.com/kalonji-tools/purba/issues/965#issuecomment-6865490125) decided this. The reagent, which a fixture tore down after the test, has retired.
4. **A chain may start from a case that expects a raise, and it then takes an input only.** `after(paid, "declined", "cart")` gives the cart after a declined payment. `after(paid, "declined")` names the product, and purba refuses it, because an act that raised has no product. This follows the third decision of [What may an assay read besides the product?](https://github.com/kalonji-tools/purba/issues/965#issuecomment-6865490125).

### Considered

| question | weighed | chosen |
|---|---|---|
| how a case seeds a state | a cell of the case seeds a builder, as [the prototype](https://github.com/kalonji-tools/purba/blob/8935e61ed9ee0f827468d87e056640df3884b2b1/prototypes/963-experiment-shape/ex3_sign_up.py#L27-L34) does | a step of a chain, so the state is one that an act reaches |
| how a chain crosses a stock | one lifetime for the whole chain, or each step builds its own state, as this issue asked | each case replays the earlier steps inside its own sample or checkpoint, so no two cases share a state |

### Facts

- **In the prototype, a chain hands a deep copy of what the earlier step left.** [`after`](https://github.com/kalonji-tools/purba/blob/8935e61ed9ee0f827468d87e056640df3884b2b1/prototypes/963-experiment-shape/experiment.py#L183-L192) runs the earlier case once, and copies its value into each later case.
- **Within one test, fixtures builds each `use(…)` once,** as [A test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-test-names-the-fixture-of-each-input.md#decision-outcome) holds. So a replayed step and the case that names the same stock read one sample.

### What it leaves

- **The form of `after`, and how a case names a step.** [What is the Python form of an experiment?](https://github.com/kalonji-tools/purba/issues/967) decides it.
- **What purba prints for a replay that agrees.** It was not decided here.
- **Kept in mind.** A replay costs the earlier acts again for each case, so a seed of a thousand rows and a deep chain are slow. A tree of forks, where each later case forks from the process of the earlier step, could run each act once. It is only an optimisation, and it needs a checkpoint inside a checkpoint for a stock.

Assisted-by: Claude:claude-opus-5-5

