## Probe 1, the script that ran

This replaces probe 1 of [the spec](https://github.com/kalonji-tools/purba/issues/1519#issuecomment-7679940911). That probe showed `probe.py` without its first two lines, a docstring and an empty line. So its line numbers did not match its output: the output names `probe.py:18` and `probe.py:19`, where the shown script had `compile` on line 16 and `exec` on line 17. It also said that the frame of `probe.py` stands for purba's loader. purba's loader calls `compile` and `exec` from Rust ([`load.rs` L1207-L1211 at `a1e51e2a`](https://github.com/kalonji-tools/purba/blob/a1e51e2a/crates/assertion/src/load.rs#L1207-L1211)), so its traceback holds no frame of the loader. The frames of `probe.py` drop out.

`probe.py`, beside `bad_syntax.py`:

```python
"""Which frames does a load keep when a module it imports, or the module itself, fails to compile?"""

import sys
import traceback
from pathlib import Path

here = Path(__file__).parent
sys.path.insert(0, str(here))
print(sys.version)

for name, source in [
    ("test_imports_bad", "import os\nimport bad_syntax\n"),
    ("test_return_at_top", "x = 1\nreturn x\n"),
]:
    path = here / f"{name}.py"
    path.write_text(source)
    try:
        code = compile(path.read_text(), str(path), "exec")
        exec(code, {"__name__": name})
    except SyntaxError as err:
        print(f"== {name}: {type(err).__name__}: {err}")
        for frame in traceback.extract_tb(err.__traceback__):
            print(f"   frame {frame.filename}:{frame.lineno} in {frame.name}")
```

`bad_syntax.py`:

```python
def f(:
    pass
```

```bash
for v in 3.13 3.14; do uv run --offline --no-project --python $v python -I probe.py 2>&1 | sed "s|$PWD|<probe>|g"; done
```

```text
3.13.13 (main, May  4 2026, 21:09:13) [Clang 22.1.3 ]
== test_imports_bad: SyntaxError: invalid syntax (bad_syntax.py, line 1)
   frame <probe>/probe.py:19 in <module>
   frame <probe>/test_imports_bad.py:2 in <module>
== test_return_at_top: SyntaxError: 'return' outside function (test_return_at_top.py, line 2)
   frame <probe>/probe.py:18 in <module>
3.14.10 free-threading build (main, Oct 26 2026, 14:06:35) [Clang 23.1.3 ]
== test_imports_bad: SyntaxError: invalid syntax (bad_syntax.py, line 1)
   frame <probe>/probe.py:19 in <module>
   frame <probe>/test_imports_bad.py:2 in <module>
== test_return_at_top: SyntaxError: 'return' outside function (test_return_at_top.py, line 2)
   frame <probe>/probe.py:18 in <module>
```

The probe runs CPython, not purba: no wheel prints the lines of the form yet.

Assisted-by: Claude:claude-opus-5-5
