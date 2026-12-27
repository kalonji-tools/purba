"""PROTOTYPE (#1807), throwaway: what an interrupt reaches while cases run side by side.

Usage: probe.py <purba> [scenario ...]    each scenario, on both designs
       probe.py --trial <json>            one trial, as JSON

It runs purba as the foreground job of a new terminal, with a parent that acts
as a shell. Linux only: it reads `ps`. Keys, one second apart:
C = Ctrl-C, Z = Ctrl-Z, T = SIGTERM to purba alone, K = SIGKILL to purba alone,
D = Ctrl-C twice within 20 ms, F = the `fg` of a shell.
"""

import collections
import concurrent.futures
import json
import os
import pathlib
import pty
import random
import re
import select
import signal
import subprocess
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).parent
DESIGNS = {"one group": {"PURBA_PROTO_GROUP": "one"}, "a group per case": {"PURBA_PROTO_NO_KERNEL": "1"}}

# name: module, keys, cases at once, trials, seconds to the first key, more environment
SCENARIOS = {
    "ctrl-c": ("wait", "C", 4, 5, 1.5, {}),
    "ctrl-c, N=1": ("wait", "C", 1, 3, 1.5, {}),
    "ctrl-c, N=16": ("wait", "C", 16, 3, 1.5, {}),
    "ctrl-c twice": ("wait", "CC", 4, 5, 1.5, {}),
    "ctrl-z": ("wait", "Z", 4, 3, 1.5, {}),
    "ctrl-z, then fg": ("wait", "ZF", 4, 3, 1.5, {}),
    "sigterm to purba": ("wait", "T", 4, 5, 1.5, {}),
    "sigterm to purba twice": ("wait", "TT", 4, 5, 1.5, {}),
    "ctrl-c, a test reads the terminal": ("tty", "C", 4, 5, 1.5, {}),
    "a test interrupts itself": ("itself", "", 4, 5, 1.5, {}),
    "ctrl-c, a slow reader": ("reader", "C", 4, 5, 1.5, {}),
    "ctrl-c twice, a slow reader": ("reader", "CC", 4, 5, 1.5, {}),
    "ctrl-c, a slow replay": ("replay", "C", 4, 5, 1.5, {}),
    "ctrl-c twice, a slow replay": ("replay", "CC", 4, 5, 1.5, {}),
    "ctrl-c between the look and the fork": ("short", "C", 4, 5, 1.6, {"PURBA_PROTO_RACE_MS": "700"}),
    "ctrl-c at a random time": ("many", "C", 4, 40, None, {}),
    "ctrl-c twice at a random time": ("many", "D", 4, 40, None, {}),
    "sigterm to purba at a random time": ("many", "T", 4, 40, None, {}),
    "ctrl-c twice, each case holds the first": ("held", "CC", 4, 5, 1.5, {}),
    "sigterm to purba twice, each case holds the first": ("held", "TT", 4, 5, 1.5, {}),
    "ctrl-c, each case has its own handler": ("counts", "C", 4, 5, 1.5, {}),
    "sigkill to purba":("wait", "K", 4, 3, 1.5, {}),
}


def alive(session: int, *skip: int) -> list[tuple[int, str, str]]:
    listed = subprocess.run(["ps", "-s", str(session), "-o", "pid=,stat=,args="], capture_output=True, text=True).stdout
    rows = [line.split(None, 2) for line in listed.splitlines()]
    return [(int(pid), stat, args) for pid, stat, args in rows if stat[0] != "Z" and int(pid) not in skip]


def trial(purba: str, module: str, keys: str, first: float, environment: dict[str, str]) -> dict[str, object]:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1807-"))
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / f"test_{module}.py").write_text((HERE / f"test_{module}.py").read_text())
    said, says = os.pipe()
    shell, terminal = pty.fork()
    if shell == 0:
        signal.signal(signal.SIGTTOU, signal.SIG_IGN)
        job = os.fork()
        if job == 0:
            os.chdir(folder)
            os.setpgid(0, 0)
            os.tcsetpgrp(0, os.getpid())
            signal.signal(signal.SIGTTOU, signal.SIG_DFL)
            # A shell ignores SIGINT for a job that it starts with `&`.
            signal.signal(signal.SIGINT, signal.SIG_DFL)
            os.environ.update(environment, PYTHONDONTWRITEBYTECODE="1")
            os.execv(purba, [purba, f"test_{module}.py"])
        os.write(says, b"%d " % job)
        while True:
            _, status = os.waitpid(job, os.WUNTRACED)
            stopped = os.WIFSTOPPED(status)
            os.write(says, b"stopped " if stopped else b"exit %d " % os.waitstatus_to_exitcode(status))
            if not stopped:
                time.sleep(60)
    job = int(os.read(said, 64))
    started = last = time.monotonic()
    text, state, sent, found, stops = b"", "", 0, {}, ""
    while time.monotonic() - started < 9.5:
        for ready in select.select([terminal, said], [], [], 0.005)[0]:
            try:
                data = os.read(ready, 65536)
            except OSError:
                continue
            if ready == terminal:
                text += data
            else:
                state = data.decode()
        now = time.monotonic()
        if "exit" in state:
            found["seconds"] = round(now - last, 2)
            break
        if "stopped" in state and not stops and now - last > 0.3:
            rows = [stat[0] for _, stat, args in alive(shell, shell) if "sleep" in args or "purba" in args]
            stops = f"{rows.count('T')} of {len(rows)} processes stopped"
        if sent < len(keys) and now - started > first + sent:
            last, key = now, keys[sent]
            sent += 1
            if key == "F":
                os.killpg(job, signal.SIGCONT)
            elif key in "TK":
                os.kill(job, signal.SIGTERM if key == "T" else signal.SIGKILL)
            else:
                os.write(terminal, {"C": b"\x03", "D": b"\x03", "Z": b"\x1a"}[key])
            if key == "D":
                time.sleep(random.uniform(0.0, 0.02))
                os.write(terminal, b"\x03")
    until = time.monotonic() + (1.5 if "K" in keys else 0.3)
    while time.monotonic() < until:
        if select.select([terminal], [], [], 0.05)[0]:
            try:
                text += os.read(terminal, 65536)
            except OSError:
                time.sleep(0.05)
    left = alive(shell, shell)
    for pid, _, _ in left:
        try:
            os.kill(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    os.kill(shell, signal.SIGKILL)
    lines = [line for line in text.decode(errors="replace").replace("\r\n", "\n").splitlines() if line]
    shown = [re.sub(r"\S*::", "", line).replace("^C", "").replace("^Z", "") for line in lines]
    return found | {
        "ends": state.strip().split(" ", 1)[-1] if state else f"still runs after {time.monotonic() - last:.0f} s",
        "stops": stops,
        "left": sorted("sleep" if "sleep" in args else "purba" for _, _, args in left),
        "shown": [line for line in shown if line and "a second interrupt exits" not in line],
        "announced": sum("a second interrupt exits" in line for line in lines),
    }


def summary(name: str, results: list[dict[str, object]]) -> str:
    many = len(results) > 10
    counted = collections.Counter()
    for result in results:
        shown = result["shown"]
        if many:
            odd = [line for line in shown if not re.search(r" (passed|interrupted)$|^\d+ cases?: [\d a-z,]*$", line)]
            count = next((line for line in shown if re.match(r"\d+ cases?:", line)), "")
            total = sum(int(number) for number in re.findall(r"(\d+) (?:passed|interrupted|unreached)", count))
            odd = [line for line in odd if "module.s process exited" not in line] + [f"{sum("process exited" in line for line in odd)} project errors for a test that never started"] * any("process exited" in line for line in odd)
            shown = [f"count {'adds up' if total == 400 else 'missing' if not count else count}", *odd]
        ends = f"{result['ends']}; left {result['left'] or 'none'}; announced {result['announced']}x"
        counted["\n      ".join([ends + (f"; {result['stops']}" if result["stops"] else ""), *shown])] += 1
    times = [result["seconds"] for result in results if "seconds" in result]
    spread = f"{min(times)}-{max(times)} s after the last key" if times else "no end"
    return f"  {name}: {spread}\n" + "\n".join(f"    {n}x {words}" for words, n in counted.most_common())


def main() -> None:
    if sys.argv[1] == "--trial":
        print(json.dumps(trial(**json.loads(sys.argv[2]))))
        return
    purba, wanted = sys.argv[1], sys.argv[2:] or list(SCENARIOS)
    random.seed(1807)
    with concurrent.futures.ThreadPoolExecutor(20) as pool:
        waiting = {}
        for name in wanted:
            module, keys, cases, trials, first, more = SCENARIOS[name]
            for design, switch in DESIGNS.items():
                environment = {"PURBA_PROTO_CASES": str(cases), "PURBA_PROTO_LIMIT_MS": "60000", "PURBA_PROTO_DEATH": "guard"}
                environment |= switch | more
                for _ in range(trials):
                    at = first if first is not None else random.uniform(0.3, 1.2)
                    asked = {"purba": purba, "module": module, "keys": keys, "first": at, "environment": environment}
                    command = [sys.executable, "-I", __file__, "--trial", json.dumps(asked)]
                    run = pool.submit(subprocess.run, command, capture_output=True, text=True)
                    waiting.setdefault((name, design), []).append(run)
        for name in wanted:
            print(f"## {name}")
            for design in DESIGNS:
                done = [run.result() for run in waiting[name, design]]
                failed = [run.stderr for run in done if run.returncode]
                print("\n".join(failed) or summary(design, [json.loads(run.stdout) for run in done]))


main()
