import sys

import purba


def runs(module: str) -> int:
    sys.argv = ["purba", module]
    return purba._main()
