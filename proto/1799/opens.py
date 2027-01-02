"""PROTOTYPE (#1799), throwaway: which .pyc files the processes of a run open, by role.

opens.py <trace of strace -f -e trace=openat,clone,clone3,fork,vfork> ...
The first process is purba, its children are zygotes (or the guard), and theirs are cases and replays.
Prints one line for each role: the count of each process, and each module with how many processes opened it.
"""
import collections, re, sys

CHILD = re.compile(r"^(\d+) .*?(?:clone3?|v?fork)(?:\(| resumed).*?= (\d+)$")
OPEN = re.compile(r'^(\d+) openat\(\w+, "([^"]+\.pyc)".*= \d+$')
ROLES = ("purba", "zygote", "case")

def read(path):
    depth, opened, order = {}, collections.defaultdict(list), []
    for line in open(path, errors="replace"):
        pid = line.split(" ", 1)[0]
        if pid not in depth:
            depth[pid] = 0 if not depth else 2
        if pid not in order:
            order.append(pid)
        if found := CHILD.match(line):
            depth[found[2]] = depth[pid] + 1
        elif found := OPEN.match(line):
            opened[pid].append(re.sub(r".*/(?:python3\.\d+|site-packages)/|__pycache__/|\.cpython-\d+t?(\.opt-\d)?\.pyc$", "", found[2]))
    return depth, opened, order

if __name__ == "__main__":
    for path in sys.argv[1:]:
        depth, opened, order = read(path)
        for role, name in enumerate(ROLES):
            pids = [pid for pid in order if min(depth[pid], 2) == role]
            files = collections.Counter(one for pid in pids for one in opened[pid])
            print(f"{name:7} {[len(opened[pid]) for pid in pids]}  " + " ".join(f"{one}:{n}" if n > 1 else one for one, n in files.items()))
