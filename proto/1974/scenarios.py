"""scenarios.py OUT PURBA [NAME...]: runs each scenario in a folder of its own, all at once, and prints each screen.

A scenario is the text of one test module, the flags of the run, and what the folder holds before it.
"""
import concurrent.futures, os, pathlib, re, signal, subprocess, sys, tempfile, time

out, purba, *only = sys.argv[1:]
QUIET = "".join(f"\ndef test_quiet_{i}():\n    time.sleep(0.05)\n    assert 1 == 1\n" for i in range(1, 4))
HEAD = "import os, shutil, sqlite3, subprocess, sys, time\nfrom pathlib import Path\nfrom purba import Samples, use\n"
SLOW = "\ndef test_writer():\n    time.sleep(0.02)\n"
END = "    time.sleep(0.02)\n    assert 1 == 1\n"
OUTSIDE = "/dev/shm" if os.path.isdir("/dev/shm") else tempfile.gettempdir()
STOCK = '''
class Name(Samples[str]):
    def sample(self): return "a"
    def discard(self, value, /): pass
'''


def write(body):
    return HEAD + QUIET + SLOW + body + END


S = {
    "append": (write("    with open('kept.txt', 'a') as f: f.write('row')\n"), 4),
    "make": (write("    Path('prices.json').write_text('{}')\n"), 4),
    "remove": (write("    Path('kept.txt').unlink()\n"), 4),
    "child-writes": (write("    subprocess.run(['sh', '-c', 'echo row >> kept.txt'], check=True)\n"), 4),
    "sqlite": (write("    c = sqlite3.connect('shop.db'); c.execute('create table t (a)'); c.commit(); c.close()\n"), 4),
    "copy2": (write("    Path('../old').write_text('x'); os.utime('../old', (1, 1)); shutil.copy2('../old', 'copied.txt')\n"), 4),
    "utime": (write("    os.utime('kept.txt', (5, 5))\n"), 4),
    "replace-from-tree": (write("    Path('a.tmp').write_text('{}'); os.replace('a.tmp', 'prices.json')\n"), 4),
    "moved-in": (HEAD + "Path('../ready.json').write_text('{}')\ntime.sleep(0.1)\n" + QUIET + SLOW + "    os.rename('../ready.json', 'prices.json')\n" + END, 4),
    "moved-from-another-disk": (write(f"    p = Path('{OUTSIDE}') / f'p1974-{{os.getpid()}}'; p.write_text('x'); shutil.move(p, 'prices.json')\n"), 4),
    "renamed": (write("    os.rename('kept.txt', 'new.txt')\n"), 4),
    "link": (write("    os.symlink('kept.txt', 'link')\n"), 4),
    "made-then-removed": (HEAD + QUIET + "\ndef test_makes():\n    Path('a').write_text('x')\n    assert 1 == 1\n\ndef test_removes():\n    time.sleep(0.3)\n    Path('a').unlink()\n    assert 1 == 1\n", 5),
    "500-files": (write("    for i in range(500): Path(f'f{i:03}.txt').write_text('x')\n"), 4),
    "cases-64": (HEAD + "import pytest\n".replace("import pytest\n", "") + "".join(f"\ndef test_reads_the_price_{i:02}():\n    time.sleep(0.5)\n    assert 1 == 1\n" for i in range(63)) + "\ndef test_writer():\n    time.sleep(0.3)\n    Path('a.txt').write_text('x')\n    time.sleep(0.2)\n    assert 1 == 1\n", 64),
    "two-groups": (HEAD + STOCK + "\ndef test_a():\n    Path('kept.txt').write_text('a')\n    assert 1 == 1\n\ndef test_b():\n    time.sleep(0.02)\n    assert 1 == 1\n\ndef test_stock(name=use(Name)):\n    Path('kept.txt').write_text('stock')\n    assert name == 'a'\n\ndef test_c():\n    Path('kept.txt').write_text('cc')\n    assert 1 == 1\n\ndef test_d():\n    time.sleep(0.02)\n    assert 1 == 1\n", 2),
    "group-of-one": (HEAD + STOCK + "\ndef test_stock(name=use(Name)):\n    assert name == 'a'\n\ndef test_middle():\n    Path('made.txt').write_text('x')\n    assert 1 == 1\n\ndef test_stock_2(name=use(Name)):\n    assert name == 'a'\n", 4),
    "raises-in-input": (HEAD + QUIET + "\ndef broken() -> int:\n    Path('left.txt').write_text('x')\n    raise OSError('no')\n\ndef test_takes(value: int = use(broken)):\n    assert value == 1\n", 4),
    "fails-and-replays": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = Path('kept.txt').read_text().count('row')\n    assert rows == 5\n    assert rows + 1 == 2\n    assert rows + 2 == 3\n", 4),
    "fails-and-replays-at-1": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = Path('kept.txt').read_text().count('row')\n    assert rows == 5\n    assert rows + 1 == 2\n    assert rows + 2 == 3\n", 1),
    "consumes-and-replays": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = iter(Path('kept.txt').read_text().split())\n    assert next(rows) == 'row'\n    assert next(rows, None) is None\n", 4),
    "consumes-and-replays-at-1": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = iter(Path('kept.txt').read_text().split())\n    assert next(rows) == 'row'\n    assert next(rows, None) is None\n", 1),
    "one-makes-others-append": (HEAD + "\ndef test_makes():\n    Path('shop.log').write_text('x')\n    assert 1 == 1\n" + "".join(f"\ndef test_appends_{i}():\n    time.sleep(0.2)\n    with open('shop.log', 'a') as f: f.write('x')\n    assert 1 == 1\n" for i in range(3)), 2),
    "each-makes-one": (HEAD + "".join(f"\ndef test_report_{i:02}():\n    Path('report-{i:02}.txt').write_text('x')\n    time.sleep(0.01)\n    assert 1 == 1\n" for i in range(12)), 4),
    "one-removes-three": (HEAD + "for i in range(5): Path(f'../run/old{i}.txt').write_text('x')\n" + QUIET + SLOW + "    for i in range(5): Path(f'old{i}.txt').unlink()\n" + END, 4),
    "replay-reads-the-file": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = Path('kept.txt').read_text().count('row')\n    assert rows == 1\n    assert rows + 1 == 2\n    assert rows + 2 == 3\n", 4),
    "replay-reads-the-file-at-1": (HEAD + QUIET + "\ndef test_writer():\n    with open('kept.txt', 'a') as f: f.write('row\\n')\n    rows = Path('kept.txt').read_text().count('row')\n    assert rows == 1\n    assert rows + 1 == 2\n    assert rows + 2 == 3\n", 1),
    "makes-a-folder": (write("    for f in ('site/a/index', 'site/a/style', 'site/b/index', 'site/style'): Path(f).parent.mkdir(parents=True, exist_ok=True); Path(f).write_text('x')\n"), 4),
    "writes-into-folders": (HEAD + "for f in 'abc': Path(f'../run/pkg/{f}').mkdir(parents=True, exist_ok=True); Path(f'../run/pkg/{f}/old').write_text('x')\n" + QUIET + SLOW + "    for f in 'abc': Path(f'pkg/{f}/new').write_text('x')\n" + END, 4),
    "removes-a-folder": (HEAD + "for f in 'abcde': Path('../run/shelf/in').mkdir(parents=True, exist_ok=True); Path(f'../run/shelf/in/{f}').write_text('x'); Path(f'../run/shelf/{f}').write_text('x')\n" + QUIET + SLOW + "    shutil.rmtree('shelf')\n" + END, 4),
    "removes-some-of-a-folder": (HEAD + "for f in 'abcde': Path('../run/shelf/in').mkdir(parents=True, exist_ok=True); Path(f'../run/shelf/in/{f}').write_text('x'); Path(f'../run/shelf/{f}').write_text('x')\n" + QUIET + SLOW + "    shutil.rmtree('shelf/in'); Path('shelf/a').unlink()\n" + END, 4),
    "changes-each-of-a-folder": (HEAD + "for f in 'abcde': Path('../run/shelf').mkdir(parents=True, exist_ok=True); Path(f'../run/shelf/{f}').write_text('x')\n" + QUIET + SLOW + "    for f in 'abcde': Path(f'shelf/{f}').write_text('yy')\n" + END, 4),
    "zygote-dies": (HEAD + QUIET + "\ndef test_writer():\n    Path('a.txt').write_text('x')\n    os.kill(os.getppid(), 9)\n    time.sleep(0.05)\n    assert 1 == 1\n" + "".join(f"\ndef test_left_{i}():\n    assert 1 == 1\n" for i in range(3)), 4),
    "interrupted": (HEAD + "\ndef test_writer():\n    Path('a.txt').write_text('x')\n    time.sleep(0.2)\n    os.kill(os.getpid(), 2)\n    time.sleep(5)\n    assert 1 == 1\n\ndef test_hangs():\n    time.sleep(5)\n    assert 1 == 1\n\ndef test_left():\n    assert 1 == 1\n", 2),
    "outside-writer": (HEAD + QUIET, 3),
    "before-the-first-case": (HEAD + QUIET, 3),
    "locked-folder": (HEAD + QUIET + "\ndef test_locks():\n    Path('box').mkdir(); Path('box/a').write_text('x'); os.chmod('box', 0)\n    assert 1 == 1\n", 4),
    "all-write-one-file": (HEAD + "".join(f"\ndef test_w{i}():\n    time.sleep({i}*0.05)\n    with open('log.txt', 'a') as f: f.write('x')\n    assert 1 == 1\n" for i in range(8)), 4),
    "names-of-cases": (HEAD + "from purba import case\n" + QUIET, 3),
}


def one(name):
    text, count = S[name]
    work = pathlib.Path(tempfile.mkdtemp(prefix=name + "-", dir=out)) / "run"
    work.mkdir()
    (work / "pyproject.toml").write_text("[tool.purba]\n")
    (work / "test_it.py").write_text(text)
    if "replay" not in name:
        (work / "kept.txt").write_text("kept")
        os.utime(work / "kept.txt", (10**9, 10**9))
    env = os.environ | {"PROTO_1974_CLOCKS": "1"}
    writer = None
    if name == "outside-writer":
        writer = subprocess.Popen(["sh", "-c", "sleep 0.02; for i in 1 2 3 4 5 6 7 8 9 10; do echo x >> server.log; sleep 0.03; done"], cwd=work)
    began = time.monotonic()
    run = subprocess.run([purba, "--cases-at-once", str(count), "--random-seed", "1", "test_it.py"], cwd=work, env=env, capture_output=True, text=True, timeout=50)
    took = time.monotonic() - began
    if writer:
        writer.wait()
    for folder in work.rglob("box"):
        folder.chmod(0o700)
    probes = [line for line in run.stderr.splitlines() if line.startswith("PROBE")]
    rest = [line for line in run.stderr.splitlines() if not line.startswith("PROBE")]
    screen = run.stdout.splitlines()
    if len(screen) > 24:
        screen = screen[:10] + [f"... {len(screen) - 20} lines ..."] + screen[-10:]
    return "\n".join([f"######## {name}, --cases-at-once {count}: exit {run.returncode}, {took:.2f} s", *screen, *(f"stderr: {line}" for line in rest[:12]), *(probes[:3])])


os.makedirs(out, exist_ok=True)
names = only or list(S)
with concurrent.futures.ThreadPoolExecutor(8) as pool:
    for text in pool.map(one, names):
        print(text, end="\n\n")
