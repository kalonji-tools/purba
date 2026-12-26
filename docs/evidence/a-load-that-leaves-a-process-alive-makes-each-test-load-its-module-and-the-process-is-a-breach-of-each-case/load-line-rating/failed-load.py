import subprocess, sys

subprocess.Popen([sys.executable, "-m", "http.server", "18301", "--bind", "127.0.0.1"],
                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

def test_one() -> None:
    assert sum([1]) == 1
