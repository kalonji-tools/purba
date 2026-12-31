"""PROTOTYPE, throwaway: what a terminal shows as cases call a debugger.

python -I probe.py <folder of a venv>... [--only <word>]

Each scenario runs in a terminal of its own, and all of them at once. It types the next word
at each prompt.
"""

import os
import pty
import re
import select
import shutil
import signal
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROMPTS = (b"(Pdb) ", b"ipdb> ", b"name? ")

# name: (what it types, the arguments of purba, the environment, a shell line around purba)
SCENARIOS = {
    "twice": ("c c", "test_twice.py", {}, ""),
    "two-cases": ("c c", "test_cases_flat.py", {}, ""),
    "set-trace-in-a-loop": ("c c c", "test_set_trace.py", {}, ""),
    "own-pdb": ("c c c c c", "test_own_pdb.py", {}, ""),
    "post-mortem": ("q q", "test_post_mortem.py", {}, ""),
    "variable-names-pdb": ("c c", "test_plain.py", {"PYTHONBREAKPOINT": "pdb.set_trace"}, ""),
    "variable-names-a-wrapper": ("c c", "test_plain.py", {"PYTHONBREAKPOINT": "hooks.wraps"}, ""),
    "variable-names-a-hook": ("Ada Bob", "test_plain.py", {"PYTHONBREAKPOINT": "hooks.ask"}, ""),
    "hook-then-pdb": ("c c", "test_mixed.py", {"PYTHONBREAKPOINT": "hooks.mixed"}, ""),
    "variable-is-0": ("", "test_plain.py", {"PYTHONBREAKPOINT": "0"}, ""),
    "stdout-is-a-file": ("c c", "test_twice.py", {}, "{} >../out.txt; echo; echo FILE; cat ../out.txt"),
    "stdin-is-no-terminal": ("", "test_twice.py", {}, "{} </dev/null"),
    "load": ("c c", "test_load.py", {}, ""),
    "each-test-loads": ("c c c c", "test_reload.py", {}, ""),
    "reads-again": ("c c c c c c", "test_reads_again.py", {}, ""),
    "no-newline": ("c c", "test_no_newline.py", {}, ""),
    "puts-stdout-back": ("c c", "test_puts_back.py", {}, ""),
    "elsewhere": ("c c c", "test_elsewhere.py", {}, ""),
    "thread": ("c", "test_threads.py", {}, ""),
    "garbage": ("c", "test_garbage.py", {}, ""),
    "colours": ("c c", "test_twice.py", {"TERM": "xterm-256color"}, ""),
    # Needs a venv with ipdb beside purba.
    "ipdb": ("c c", "test_ipdb.py", {}, ""),
    "ipdb-by-the-variable": ("c c", "test_plain.py", {"PYTHONBREAKPOINT": "ipdb.set_trace"}, ""),
    # Without a breakpoint, `continue` takes the debugger off before purba starts.
    "pdb-before-purba": ("c c c q", "test_plain.py", {"PYTHONPATH": "."}, "{python} -m pdb -c 'break test_plain.py:2' -c continue {}"),
}


def screen(venv: Path, name: str) -> str:
    typed, module, variables, shell = SCENARIOS[name]
    words = typed.split()
    with tempfile.TemporaryDirectory() as folder:
        run = Path(folder, "run")
        shutil.copytree(HERE / "run", run)
        purba = f"{venv}/bin/purba"
        line = shell.replace("{python}", f"{venv}/bin/python").replace("{}", purba, 1) or purba
        line = line.replace(purba, f"{purba} {module}", 1)
        child, terminal = pty.fork()
        if child == 0:
            os.chdir(run)
            keep = {"PATH": os.environ["PATH"], "HOME": folder, "TERM": "dumb"}
            os.execvpe("sh", ["sh", "-c", line], keep | {"PURBA_RANDOM_SEED": "81"} | variables)
        shown, prompts, ended = b"", 0, ""
        while True:
            if not select.select([terminal], [], [], 15)[0]:
                os.kill(child, signal.SIGKILL)
                ended = "HANGS: nothing came for 15 s\n"
                break
            try:
                read = os.read(terminal, 65536)
            except OSError:
                break
            if not read:
                break
            shown += read
            if words and sum(shown.count(prompt) for prompt in PROMPTS) > prompts:
                prompts += 1
                time.sleep(0.05)
                os.write(terminal, words.pop(0).encode() + b"\n")
        _, status = os.waitpid(child, 0)
        os.close(terminal)
    text = shown.decode(errors="replace").replace("\r\n", "\n")
    text = re.sub(r"> /\S*/([^/\s]+\.py\()", r"> \1", text).replace("\x1b", "ESC")
    left = f"NOT TYPED: {' '.join(words)}\n" if words else ""
    return f"{text}{ended}{left}exit {os.waitstatus_to_exitcode(status)}\n"


def main() -> None:
    arguments = sys.argv[1:]
    only = ""
    if "--only" in arguments:
        at = arguments.index("--only")
        only = arguments[at + 1]
        del arguments[at : at + 2]
    names = [name for name in SCENARIOS if only in name]
    runs = [(Path(venv).resolve(), name) for name in names for venv in arguments]
    with ThreadPoolExecutor(12) as pool:
        screens = pool.map(lambda run: screen(*run), runs)
        before = ""
        for (venv, name), text in zip(runs, screens, strict=True):
            same = text == before
            print(f"=== {name}, {venv.name}{': the same' if same else ''}")
            if not same:
                print(text)
            before = text


main()
