"""Run a command and split its CPU time: its own process against all it forked.

Usage: python -I cpu-split.py <runs> <command> [args...]

For each run it waits for the command to exit without reaping it (WNOWAIT),
then reads /proc/<pid>/stat of the zombie: utime + stime are the command's own
process (purba), cutime + cstime are the children it waited for (each zygote,
and through it each test's process and replay). Prints one line per run, in
seconds: wall, own, children.
"""

import os
import subprocess
import sys
import time

TICK = os.sysconf("SC_CLK_TCK")


def run_once(argv: list[str]) -> tuple[float, float, float]:
    start = time.perf_counter()
    proc = subprocess.Popen(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    os.waitid(os.P_PID, proc.pid, os.WEXITED | os.WNOWAIT)
    wall = time.perf_counter() - start
    with open(f"/proc/{proc.pid}/stat") as stat:
        # Field 2 (comm) may hold spaces; it ends at the last ')'.
        fields = stat.read().rsplit(")", 1)[1].split()
    # After ')' the list starts at field 3, so utime (14) is index 11.
    utime, stime, cutime, cstime = (int(f) for f in fields[11:15])
    proc.wait()
    return wall, (utime + stime) / TICK, (cutime + cstime) / TICK


def main() -> None:
    runs = int(sys.argv[1])
    argv = sys.argv[2:]
    assert argv, "give a command after the count of runs"
    for _ in range(runs):
        wall, own, children = run_once(argv)
        print(f"wall {wall:.3f} own {own:.2f} children {children:.2f}")


if __name__ == "__main__":
    main()
