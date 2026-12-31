"""What else can meet the limit: names beyond ASCII, a deep stack, and SIGUSR1 in the tester's own hands."""

import faulthandler
import os
import signal
import subprocess
import sys
import tempfile
import time


def wärtet() -> None:
    time.sleep(300)


def test_calls_a_name_beyond_ascii() -> None:
    wärtet()
    got = 1
    assert got == 1


def deep(n: int) -> int:
    if n == 0:
        time.sleep(300)
        return 0
    return deep(n - 1)


def test_goes_deep() -> None:
    got = deep(150)
    assert got == 0


def test_sends_itself_the_signal() -> None:
    os.kill(os.getpid(), signal.SIGUSR1)
    got = 1
    assert got == 1


def fork_and_signal() -> int:
    pid = os.fork()
    if pid == 0:
        os.kill(os.getpid(), signal.SIGUSR1)
        time.sleep(5)
    return int(os.waitpid(pid, 0)[1] == signal.SIGUSR1)


# purba: suppress[second-path] a fork takes both
def test_forks_a_child_that_dies_by_the_signal() -> None:
    status = fork_and_signal()
    assert status == 1


def test_starts_a_program_that_dies_by_the_signal() -> None:
    code = subprocess.run([sys.executable, "-c", "import os; os.kill(os.getpid(), 10)"], check=False).returncode
    assert code == -10


def test_registers_faulthandler_for_the_signal() -> None:
    file = tempfile.TemporaryFile()
    faulthandler.register(signal.SIGUSR1, file=file, all_threads=False)
    os.kill(os.getpid(), signal.SIGUSR1)
    got = file.seek(0, 2)
    assert got > 20
