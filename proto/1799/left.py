"""PROTOTYPE (#1799), throwaway: what the cases of the runs of own.sh that exit 0 still open. left.py <folder that own.sh printed last>"""
import collections, sys
from opens import read
root = sys.argv[1]
left, folders, clean = collections.defaultdict(set), collections.Counter(), collections.Counter()
for line in open(root + "/codes"):
    code, name = line.split()
    if code != "0": continue
    depth, opened, order = read(f"{root}/runs/{name.replace('/', '-')}/trace")
    files = {one for pid in order if depth[pid] >= 2 for one in opened[pid]}
    folders[name.split("/")[0]] += 1; clean[name.split("/")[0]] += not files
    if files: left[name] = files
print("runs that exit 0, by folder (clean/all):", "  ".join(f"{f} {clean[f]}/{n}" for f, n in sorted(folders.items())))
for name, files in sorted(left.items()): print(f"  {name}: {len(files)}: {' '.join(sorted(files))[:150]}")
