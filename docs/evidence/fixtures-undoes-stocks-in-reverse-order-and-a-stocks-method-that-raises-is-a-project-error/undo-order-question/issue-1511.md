## Question

**In what order does fixtures undo the stocks of a case?**

```python
class Server(Samples[Url], Fingerprints[Url]): ...   # sample starts a database server on a fixed port, discard stops it
class Users(Checkpoints[Url, int], Fingerprints[Url]): ...   # open connects to that port, restore deletes the rows that the case added

def test_join(url: Url = use(Server), users: Url = use(Users)) -> None: ...
```

When fixtures discards `Server` first, the `restore` of `Users` finds no server, and raises.

## Facts

- No record on `main` gives the order in which fixtures undoes the stocks of a case ([the record that fixtures undoes only a stock, L46-L50](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L46-L50), [the record of a stock's undo, L84-L91](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84-L91)).
- The 1015 runner undoes each stock in the order that the case built it ([`run.py` L2699 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2699)). It calls the class of a stock with only the values that a case sets ([L2252](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2252)), so a stock takes no other stock through `use`. Two stocks can still depend on each other outside purba, as `Users` depends on the port of `Server` above.
- pytest 9.0.2 tears fixtures down in the reverse order of their setup. A test that takes `server`, then `db`, prints `teardown db`, then `teardown server` (the probe below).
- [What does purba do when the undo or a fingerprint of a stock raises, or a later stock of the case does not build?](https://github.com/kalonji-tools/purba/issues/1505) decided that a `restore` or a `discard` that raises is a project error of the case, and that fixtures still undoes each other stock.

## Decide

1. The order in which fixtures undoes the stocks of a case: the order of their build, its reverse, or another order.

<details>
<summary>The probe of pytest's order</summary>

pytest 9.0.2 on CPython 3.13, with `uv run --no-project -p 3.13 --with 'pytest==9.0.2' pytest -q -s -p no:cacheprovider test_order.py`.

```python
import pytest

@pytest.fixture
def server():
    print("\nsetup server")
    yield "url"
    print("teardown server")

@pytest.fixture
def db():
    print("setup db")
    yield "db"
    print("teardown db")

def test_get(server, db):
    assert server == "url"
```

```text
setup server
setup db
.teardown db
teardown server

1 passed in 0.00s
```

</details>

Assisted-by: Claude:claude-opus-5-5
