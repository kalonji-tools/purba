import os
import subprocess

PURBA = os.getppid()
STRIKES = "sleep 1; kill -TERM $0; sleep 1; kill -TERM $0"


# On macOS, the prompt sends the first signal to its whole process group again:
# https://github.com/apple-oss-distributions/libedit/blob/6e1e17138f/src/sig.c#L106
# That can be the second interrupt, and it must not end the shell.
def strike() -> None:
    subprocess.Popen(["sh", "-c", STRIKES, str(PURBA)], start_new_session=True)


def test_one() -> None:
    breakpoint()
