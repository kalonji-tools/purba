"""roles.py <purba>: one SIGINT to each process of a run by itself, named by its role."""
import collections, os, signal, subprocess, sys, tempfile, time
from pathlib import Path
import probe
TEST = "import os\nimport time\nfrom pathlib import Path\n\n\ndef test_waits():\n    Path('../pids').write_text(f'{os.getpid()} {os.getppid()}')\n    time.sleep(1.5)\n    assert 1 == 1\n\n\ndef test_later():\n    assert 1 == 1\n"
for role in ("purba", "zygote", "test", "guard"):
    root = Path(tempfile.mkdtemp(prefix="roles-")) / "run"; root.mkdir()
    (root / "pyproject.toml").write_text("[tool.purba]\n"); (root / "test_a.py").write_text(TEST)
    child = subprocess.Popen([sys.argv[1], "test_a.py"], cwd=root, start_new_session=True, preexec_fn=probe.defaults, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    pids = root.parent / "pids"
    while not pids.exists() or not pids.read_text(): time.sleep(0.01)
    test, zygote = map(int, pids.read_text().split())
    group = {int(p) for p in subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True).stdout.split()}
    (guard,) = group - {child.pid, test, zygote}
    os.kill({"purba": child.pid, "zygote": zygote, "test": test, "guard": guard}[role], signal.SIGINT)
    out, err = child.communicate(timeout=15)
    print(f"{role}: exit {child.returncode}; " + "; ".join(line for line in out.splitlines() if line.startswith(("test_a", "2 cases"))))
