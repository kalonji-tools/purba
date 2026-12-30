#!/usr/bin/env bash
# probes.sh <venv of the prototype>: what the spec of #1789 says of the walk, each probe in a new folder.
# It prints the version, and then what each run printed, without the rows about a rerun and its seed.
bin=$(realpath "$1")/bin all=$(mktemp -d); trap 'rm -rf "$all"' EXIT
export PURBA_PROTO_WORDS=put-back-first PURBA_PROTO_FIELD=mtime PYTHONDONTWRITEBYTECODE=1 NO_COLOR=1
echo "$("$bin/python" -VV | head -1), $(uname -sr), $(stat -f -c %T "$all")"
new() { cd "$(mktemp -d "$all/XXXX")" || exit; printf '\n## %s\n' "$1"; echo '[tool.purba]' >pyproject.toml; }
show() { grep -v '^rerun\|^--random\|^$'; }
run() { "$bin/purba" "$@" 2>&1 | show; }

new "two runs in one folder: the walk off, then on"
echo light >theme
cat >test_theme.py <<'P'
from pathlib import Path


def test_the_theme_is_light_at_first() -> None:
    assert Path("theme").read_text() == "light\n"


def test_a_switch_gives_the_new_theme() -> None:
    Path("theme").write_text("dark\n")
    assert Path("theme").read_text() == "dark\n"
P
for field in off mtime; do
    echo light >theme
    for number in 1 2; do echo "# walk $field, run $number"; PURBA_PROTO_FIELD=$field run; done
done

new "an interrupted case"
cat >test_a.py <<'P'
import time
from pathlib import Path


def test_waits() -> None:
    mark = Path("mark")
    mark.write_text("x")
    time.sleep(5)
    mark.unlink()
    assert not mark.exists()
P
setsid env --default-signal=INT "$bin/purba" >"$all/out" 2>&1 & pid=$!
for _ in $(seq 100); do [ -e mark ] && break; sleep 0.05; done
kill -INT -"$pid"; wait "$pid"; echo "# exit $?"; show <"$all/out"; echo "# the folder holds: $(ls | paste -sd' ')"

new "a case that ends by os._exit, and one that returns"
cat >test_b.py <<'P'
import os
from pathlib import Path

from purba import use


def rows() -> list[int]:
    return [1]


def test_ends(got: list[int] = use(rows)) -> None:
    Path("left").write_text(str(got))
    os._exit(3)


def test_returns(got: list[int] = use(rows)) -> None:
    size = Path("made").write_text(str(got))
    assert size == 3
P
run

new "the folders that the walk passes by, and .git"
mkdir -p env/lib .git sub/__pycache__ .purba; touch env/pyvenv.cfg
cat >test_c.py <<'P'
from pathlib import Path


def test_virtual_environment() -> None:
    assert Path("env/lib/a").write_text("x") == 1


def test_cache() -> None:
    assert Path("sub/__pycache__/a").write_text("x") == 1


def test_purba() -> None:
    assert Path(".purba/a").write_text("x") == 1


def test_git() -> None:
    assert Path(".git/a").write_text("x") == 1
P
run

new "the start folder is itself a virtual environment"
touch pyvenv.cfg
cat >test_d.py <<'P'
from pathlib import Path


def test_makes() -> None:
    assert Path("a").write_text("x") == 1
P
run

new "a link, a file behind a link, an empty folder, a mode, and a time set back"
mkdir "$all/outside"; ln -s "$all/outside" behind; echo x >kept
cat >test_e.py <<'P'
import os
from pathlib import Path


def test_link() -> None:
    Path("link").symlink_to("/usr")
    assert str(Path("link").readlink()) == "/usr"


def test_behind_a_link() -> None:
    assert Path("behind/a").write_text("x") == 1


def test_empty_folder() -> None:
    Path("empty").mkdir()
    assert [path.name for path in Path("empty").iterdir()] == []


def test_mode() -> None:
    Path("kept").chmod(0o600)
    assert Path("kept").read_text() == "x\n"


def test_time_set_back() -> None:
    was = Path("kept").stat().st_mtime_ns
    Path("kept").write_text("y\n")
    os.utime("kept", ns=(was, was))
    assert Path("kept").read_text() == "y\n"
P
run

for way in "off|" "mtime|" "mtime|# purba: suppress[file-changed-in-tree] the cache is wanted"; do
    new "a case that needs a replay: the walk ${way%%|*}, $([ -n "${way#*|}" ] && echo suppressed || echo not suppressed)"
    export RUNS=$all/runs; : >"$RUNS"
    cat >test_f.py <<P
import os
import threading
from pathlib import Path


${way#*|}
def test_cache() -> None:
    with open(os.environ["RUNS"], "a") as runs:
        runs.write("run\n")
    waits = threading.Thread(target=threading.Event().wait, daemon=True)
    waits.start()
    size = Path("cache").write_text("xy")
    text = Path("cache").read_text()
    assert size == 2
    assert text == "xy"
P
    PURBA_PROTO_FIELD=${way%%|*} run; echo "# the test ran $(wc -l <"$RUNS") time(s)"
done

new "a file that only a replay leaves"
cat >test_replay.py <<'P'
import threading
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def scratch():
    path = Path("scratch.txt")
    path.write_text("a")
    try:
        yield path
    finally:
        path.unlink()


def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with scratch() as path:
        got = path.read_text()
        assert got == "a"
        assert len(got) == 1


def test_next() -> None:
    assert Path("test_replay.py").name == "test_replay.py"
P
run; echo "# the folder holds: $(ls | paste -sd' ')"

new "purba's own output in the tree: a file, and a pipe to tee"
cat >test_g.py <<'P'
from pathlib import Path


def test_one() -> None:
    assert Path("test_g.py").name == "test_g.py"


def test_two() -> None:
    assert Path("test_g.py").name == "test_g.py"


def test_three() -> None:
    assert Path("test_g.py").name == "test_g.py"
P
"$bin/purba" >out.txt 2>&1; echo "# purba > out.txt"; show <out.txt
"$bin/purba" 2>&1 | tee tee.txt >/dev/null; echo "# purba | tee tee.txt"; show <tee.txt

new "a module that each case loads in its own process, and that writes a file as it loads"
cat >test_h.py <<'P'
import os
import threading
from pathlib import Path

threading.Thread(target=threading.Event().wait, daemon=True).start()
Path("loaded").write_text(str(os.getpid()))


def test_one() -> None:
    assert Path("test_h.py").name == "test_h.py"


def test_two() -> None:
    assert Path("test_h.py").name == "test_h.py"
P
run

new "a case that locks a folder, and the case after it"
mkdir vault; echo x >vault/key
cat >test_i.py <<'P'
from pathlib import Path


def test_locks() -> None:
    Path("vault").chmod(0)
    assert Path("vault").name == "vault"


def test_after() -> None:
    assert Path("vault").name == "vault"
P
run; chmod 700 vault
