#!/usr/bin/env bash
# Probe the claims that the raters share, before the README states them.
# $1 = a python with flask and loguru. Run after ../rules/derive.py.
set -euo pipefail
P="$1"
H="$(cd "$(dirname "$0")/.." && pwd)"
K="${H}/../rating-1457/benchmark"

# $1 = the version, $2 = a python edit of test_blog.py as `t`; prints the unique lines of the run
# that name App, each with its count, then the summary line and the exit code.
run() {
  local w code
  w="$(mktemp -d)"
  cp -r "${K}/none/tests" "${w}/tests"
  cp -r "${K}/pytest/app" "${w}/app"
  cp "${H}/forms/$1/run.py" "${H}/forms/$1/cases.py" "${w}/"
  "${P}" -I -c "import pathlib, sys; f = pathlib.Path(sys.argv[1]); t = f.read_text(); $2; f.write_text(t)" \
    "${w}/tests/flaskr/test_blog.py"
  code=0
  (cd "${w}" && env -i PYTHONPATH=app PATH=/usr/bin:/bin TMPDIR="${w}" "${P}" run.py tests >"${w}/out.txt" 2>&1) || code=$?
  { grep 'App' "${w}/out.txt" || echo 'no line names App'; } | sed -e "s#${w}#.#g" -e 's/^ *//' | sort | uniq -c
  echo 'in the order of the run:'
  { grep -m2 'App' "${w}/out.txt" || true; } | sed -e 's/^ */  /' -e 's/: .*//'
  grep '══' "${w}/out.txt" | cut -d'(' -f1 | sed 's/ *$//'
  echo "exit ${code}"
  rm -rf "${w}"
}
CLASS='"class App(Samples[Flask], Fingerprints[Flask]):\n"'
DICARD='t = t.replace("    def discard(self, value: Flask, /)", "    def dicard(self, value: Flask, /)")'
YIELD='t = t.replace("        return app\n", "        yield app\n\n        os.close(self.db_fd)\n        os.unlink(db_path)\n"); t = t.replace("    def discard(self, value: Flask, /) -> None:\n        # close and remove the temporary database\n        os.close(self.db_fd)\n        os.unlink(value.config[\"DATABASE\"])\n\n", "")'

echo '== 1. the line of "main" on seed 3, followed with an empty discard, passes, and dicard stays'
run main "${DICARD}; t = t.replace('    def fingerprint(', '    def discard(self, value: Flask, /) -> None:\n        pass\n\n    def fingerprint(')"

echo '== 2. "each" on seed 4: the lacked discard before the yield, each line once for each refused case'
run each "${YIELD}"

echo '== 3. "main" and "exact" on seeds 4 and 5: one line, and no word of a fault after it'
run main "${YIELD}"
run exact "${DICARD}; t = t.replace(${CLASS}, 'class App(Samples[Flask]):\n')"

echo '== 4. seed 1 with Samples dropped in place of Checkpoints, in "both": three lacked methods, no rename'
run both "t = t.replace('from cases import Fingerprints,', 'from cases import Checkpoints, Fingerprints,'); t = t.replace(${CLASS}, 'class App(Checkpoints[Flask, int], Fingerprints[Flask]):\n')"

echo '== 5. the lines that the raters cite in the port: class, return, discard, fingerprint'
sed -n '22p;37p;39p;44p' "${K}/none/tests/flaskr/test_blog.py"
