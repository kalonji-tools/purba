"""R6: each test of test_r3_lines.py called by hand, outside the runner."""

import test_r3_lines as t

for name in sorted(n for n in dir(t) if n.startswith("test_")):
    try:
        getattr(t, name)()
        print(f"{name}: returned")
    except BaseException as e:  # noqa: BLE001 - the probe prints what each raised
        print(f"{name}: {type(e).__name__} (AssertionError: {isinstance(e, AssertionError)}): {e}")
