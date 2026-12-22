**Probe: a commit to a SQLite file changes the mtime of its folder, and `open(…, "x")` raises on a file that exists.** Two facts of the new record's Context link it. CPython 3.13.18 and SQLite 3.53.3 on Linux, ext4, each script in an empty folder, run as `python3 -I <script> <empty folder>`.

`journal.py`:

```text
journal_mode = delete
files after the commit = ['users.db']
a commit changed the folder's mtime = True
python 3.13.18 sqlite 3.53.3 Linux
```

`exclusive.py`:

```text
first open(..., 'x'): OK
second open(..., 'x') raised FileExistsError
python 3.13.18 Linux
```

<details>
<summary>journal.py</summary>

```python
"""Does a commit to a SQLite file in a folder change the folder's mtime?

Usage: python3 -I journal.py <empty folder>
"""

import os
import sqlite3
import sys
import time

folder = sys.argv[1]
db = os.path.join(folder, "users.db")
setup = sqlite3.connect(db)
setup.execute("create table users (name text)")
setup.commit()
setup.close()


def mtime() -> int:
    return os.stat(folder).st_mtime_ns


before = mtime()
time.sleep(0.01)
conn = sqlite3.connect(db)
mode = conn.execute("pragma journal_mode").fetchone()[0]
conn.execute("insert into users values ('ann')")
conn.commit()
conn.close()
print("journal_mode =", mode)
print("files after the commit =", sorted(os.listdir(folder)))
print("a commit changed the folder's mtime =", before != mtime())
print("python", sys.version.split()[0], "sqlite", sqlite3.sqlite_version, os.uname().sysname)
```

</details>

<details>
<summary>exclusive.py</summary>

```python
"""Does open(path, "x") raise when the file exists?

Usage: python3 -I exclusive.py <empty folder>
"""

import os
import sys

path = os.path.join(sys.argv[1], "users.csv")
with open(path, "x") as first:
    first.write("ann\n")
print("first open(..., 'x'): OK")
try:
    open(path, "x")
    print("second open(..., 'x'): OK")
except OSError as err:
    print(f"second open(..., 'x') raised {type(err).__name__}")
print("python", sys.version.split()[0], os.uname().sysname)
```

</details>

Assisted-by: Claude:claude-opus-5-5
