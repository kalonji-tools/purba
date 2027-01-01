"""What the processes of a group do now: their states, and on macOS the stack of each."""
import shutil
import subprocess


def look(group: int, words: str, stacks: bool) -> None:
    ps = ["ps", "-A", "-o", "pid=,ppid=,pgid=,stat=,command="]
    lines = subprocess.run(ps, capture_output=True, text=True).stdout.splitlines()
    rows = [line.split(None, 4) for line in lines]
    rows = [row for row in rows if len(row) == 5 and row[2] == str(group)]
    print(f"   -- {words}", flush=True)
    for pid, ppid, _, stat, command in rows:
        print(f"      {pid} (of {ppid}) {stat} {command[-60:]}")
    if not (stacks and shutil.which("sample")):
        return
    for pid, _, stat, command in [(r[0], r[1], r[3], r[4]) for r in rows]:
        if "purba" not in command or stat[0] == "Z":
            continue
        took = subprocess.run(["sudo", "sample", pid, "1", "-mayDie"], capture_output=True, text=True)
        text = took.stdout.split("Call graph:")[-1].split("Total number in stack")[0]
        frames = [line for line in text.splitlines() if line.strip()]
        print(f"      == the stack of {pid}")
        print("\n".join("      " + line[:150] for line in frames[-14:]), flush=True)
