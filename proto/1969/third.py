import os, signal, subprocess, sys, tempfile, time
from pathlib import Path
import probe
probe.S = {"three, nobody reads until the end": ({"test_a.py": probe.HEAD + "def test_big():\n    hangs('x' * 900_000)\n    assert 1 == 1\n"}, [("purba", "INT"), ("purba", "INT")], False)}
root = Path(tempfile.mkdtemp(prefix="third-")) / "run"; root.mkdir()
(root / "pyproject.toml").write_text("[tool.purba]\n"); (root / "helps.py").write_text(probe.HANGS)
(root / "test_a.py").write_text(probe.S["three, nobody reads until the end"][0]["test_a.py"])
mark = root.parent / "mark"
for masked in (False, True):
    mark.unlink(missing_ok=True)
    def start():
        probe.defaults()
        if masked: signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGALRM})
    child = subprocess.Popen([sys.argv[1], "test_a.py"], cwd=root, env=dict(os.environ, MARK=str(mark), PYTHONPATH=str(root)), start_new_session=True, preexec_fn=start, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    while not mark.exists(): time.sleep(0.01)
    time.sleep(0.3); os.kill(child.pid, signal.SIGINT); time.sleep(0.3); os.kill(child.pid, signal.SIGINT)
    begin = time.monotonic()
    try: child.wait(4); print(f"SIGALRM masked {masked}: purba died {time.monotonic() - begin:.2f} s after the second, exit {child.returncode}")
    except subprocess.TimeoutExpired:
        os.kill(child.pid, signal.SIGINT); begin = time.monotonic(); child.wait(4)
        print(f"SIGALRM masked {masked}: purba still waits after 4 s, and died {time.monotonic() - begin:.2f} s after a third, exit {child.returncode}")
    child.stdout.close()
