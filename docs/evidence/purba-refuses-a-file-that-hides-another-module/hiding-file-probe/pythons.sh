#!/usr/bin/env bash
# pythons.sh <python>...: whether each Python holds the package `test` and lists it as standard, and whether `math` is built in.
for python in "$@"; do
  "${python}" -c 'import importlib.util, platform, sys
print(platform.python_version(), "holds test:", importlib.util.find_spec("test") is not None,
      "- lists it:", "test" in sys.stdlib_module_names, "- math is built in:", "math" in sys.builtin_module_names)'
done
