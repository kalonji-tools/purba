import faulthandler
import os
import signal
import subprocess
import tempfile


def test_starts_a_program_that_the_signal_ends() -> None:
    ended = subprocess.run(["sh", "-c", "kill -USR1 $$"], check=False)
    assert signal.Signals(-ended.returncode).name == "SIGUSR1"


def test_registers_faulthandler_for_the_signal() -> None:
    with tempfile.TemporaryFile() as file:
        faulthandler.register(signal.SIGUSR1, file=file)
        os.kill(os.getpid(), signal.SIGUSR1)
        assert file.seek(0, os.SEEK_END) > 0
