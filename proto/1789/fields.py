# For each act on a file that existed before: does its size, mtime or ctime differ after it?
import os, shutil, sqlite3, sys, time
from pathlib import Path
os.chdir(sys.argv[1])
def seen(p):
    try: s = os.lstat(p)
    except FileNotFoundError: return None
    return s.st_size, s.st_mtime_ns, s.st_ctime_ns
def copy2_back():
    shutil.copy2("f", "keep"); Path("f").write_text("dirty dirty"); shutil.copy2("keep", "f")
def copy_back():
    shutil.copy("f", "keep"); Path("f").write_text("dirty dirty"); shutil.copy("keep", "f")
def rename_back():
    os.rename("f", "g"); os.rename("g", "f")
def link():
    os.link("f", "hard"); os.unlink("hard")
def copy2_other():
    Path("other").write_text("other"); os.utime("other", (1, 1)); shutil.copy2("other", "f")
def utime_back():
    s = os.stat("f"); Path("f").write_text("HELLO"); os.utime("f", ns=(s.st_atime_ns, s.st_mtime_ns))
def db_read():
    c = sqlite3.connect("db"); c.execute("select * from t").fetchall(); c.close()
def db_rollback():
    c = sqlite3.connect("db"); c.execute("insert into t values (2)"); c.rollback(); c.close()
acts = {
 "read it": ("f", lambda: Path("f").read_text()),
 "write the same bytes": ("f", lambda: Path("f").write_text("hello")),
 "write other bytes of one size": ("f", lambda: Path("f").write_text("HELLO")),
 "append": ("f", lambda: open("f", "a").write("x")),
 "open to append, write nothing": ("f", lambda: open("f", "a").close()),
 "chmod": ("f", lambda: os.chmod("f", 0o600)),
 "chmod and back": ("f", lambda: (os.chmod("f", 0o600), os.chmod("f", 0o644))),
 "a hard link to it, made and removed": ("f", link),
 "rename and back": ("f", rename_back),
 "change, then copy back with copy2": ("f", copy2_back),
 "change, then copy back with copy": ("f", copy_back),
 "copy2 of another file of one size over it": ("f", copy2_other),
 "other bytes of one size, mtime set back": ("f", utime_back),
 "touch": ("f", lambda: Path("f").touch()),
 "sqlite: read": ("db", db_read),
 "sqlite: insert, then rollback": ("db", db_rollback),
}
for name, (file, act) in acts.items():
    for p in ("f", "keep", "other", "db"): Path(p).unlink(missing_ok=True)
    Path("f").write_text("hello"); os.chmod("f", 0o644)
    c = sqlite3.connect("db"); c.execute("create table t (n)"); c.execute("insert into t values (1)"); c.commit(); c.close()
    time.sleep(0.02)
    old = seen(file); act(); new = seen(file)
    d = ["differs" if a != b else "-" for a, b in zip(old, new)]
    print(f"{name:42} size {d[0]:8} mtime {d[1]:8} ctime {d[2]:8}")
# How often do two writes in a row leave one time?
same = 0
for _ in range(3000):
    Path("f").write_text("hello"); a = seen("f"); Path("f").write_text("HELLO"); same += a == seen("f")
print("two writes of one size, a stat between them: the same time in", same, "of 3000")
