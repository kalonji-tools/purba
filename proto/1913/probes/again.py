"""PROTOTYPE, throwaway: starts purba again with the seed of the run as Python's hash seed."""
import os, sys
if "PYTHONHASHSEED" not in os.environ:
    given = sys.argv[sys.argv.index("--random-seed") + 1] if "--random-seed" in sys.argv else None
    os.environ["PYTHONHASHSEED"] = given or str(int.from_bytes(os.urandom(4)))
    os.execv(sys.executable, [sys.executable, *sys.orig_argv[1:]])
from purba import _main
if "--random-seed" not in sys.argv:
    sys.argv += ["--random-seed", os.environ["PYTHONHASHSEED"]]
sys.exit(_main())
