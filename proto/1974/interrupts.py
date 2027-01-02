import os, pathlib, signal, subprocess, sys, tempfile, time
purba = sys.argv[1]
for count in (1, 2):
    w = pathlib.Path(tempfile.mkdtemp(prefix="p1974-int-")); (w / "pyproject.toml").write_text("[tool.purba]\n")
    (w / "test_it.py").write_text("import time\nfrom pathlib import Path\n\n\ndef test_writer() -> None:\n    Path('a.txt').write_text('x')\n    try:\n        time.sleep(5)\n    finally:\n        time.sleep(1)\n    assert 1 + 1 == 2\n\n\ndef test_other() -> None:\n    time.sleep(5)\n    assert 1 + 1 == 2\n")
    p = subprocess.Popen([purba, "--cases-at-once", "2", "test_it.py"], cwd=w, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
    for _ in range(count):
        time.sleep(0.4); os.killpg(p.pid, signal.SIGINT)
    print(f"######## {count} interrupt(s), exit", end=" "); out = p.communicate(timeout=20)[0]; print(p.returncode); print(out)
