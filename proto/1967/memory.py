import os, resource, subprocess, sys, tempfile
LONG = "import os\n\n\ndef test_long() -> None:\n    for _ in range(1600):\n        os.write(1, b'y' * 65535 + b'\\n')\n    got = 1\n    assert got == 2\n"
with tempfile.TemporaryDirectory() as d:
    open(d + "/pyproject.toml", "w").write("[tool.purba]\n"); open(d + "/test_a.py", "w").write(LONG)
    subprocess.run([sys.argv[1]], cwd=d, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print(os.path.dirname(os.path.dirname(sys.argv[1])).split("-")[-1], resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024, "MB at most in one process")
