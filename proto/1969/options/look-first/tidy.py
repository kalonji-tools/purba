"""tidy.py <venv> <1 or 2>: one or two Ctrl-C to a test that removes its own file in a finally"""
import os, signal, subprocess, sys, time
from pathlib import Path
marker, row = Path("/tmp/claude-1969/pred/marker-tidy"), Path("tidy/row.txt")
marker.unlink(missing_ok=True); row.unlink(missing_ok=True)
run = subprocess.Popen([f"/tmp/claude-1969/venv-{sys.argv[1]}-3.14/bin/purba", "test_tidy.py", "--random-seed", "7"], cwd="tidy",
    stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, start_new_session=True,
    preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
while not marker.exists(): time.sleep(0.005)
for _ in range(int(sys.argv[2])):
    time.sleep(0.4); os.killpg(run.pid, signal.SIGINT)
print(f"== {sys.argv[1]}, {sys.argv[2]} Ctrl-C"); print(run.communicate()[0], end=""); print("row.txt left:", row.exists())
