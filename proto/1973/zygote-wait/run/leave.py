import os, time
from pathlib import Path
def leave():
    pid = os.fork()
    if pid == 0:
        null = os.open(os.devnull, os.O_RDWR)
        os.dup2(null, 1)
        os.dup2(null, 2)
        time.sleep(6)
        os._exit(0)
    Path("../held").write_text(str(pid))
