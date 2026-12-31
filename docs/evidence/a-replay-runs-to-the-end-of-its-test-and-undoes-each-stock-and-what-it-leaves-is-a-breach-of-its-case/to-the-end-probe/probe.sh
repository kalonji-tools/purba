#!/usr/bin/env bash
# probe.sh <purba>: three modules, each in a new folder, with the purba at that path.
# It interrupts a run after 5 s, and leaves each folder.
modules=$(mktemp -d)
RAISES=$(mktemp)
export RAISES
cat > "$modules/test_queue.py" <<'P'
import queue
import threading


def test_reads_what_a_thread_puts() -> None:
    box: queue.Queue[int] = queue.Queue(maxsize=1)

    def put() -> None:
        for number in (1, 2, 3):
            box.put(number)

    threading.Thread(target=put).start()
    assert box.get() == 1
    assert box.get() == 2
    assert box.get() == 3
P
cat > "$modules/test_raise.py" <<'P'
import os
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path


@contextmanager
def requests() -> Iterator[list[str]]:
    left = ["/a", "/b"]
    yield left
    if left:
        Path(os.environ["RAISES"]).write_text(f"raises: never requested: {left}\n")
        raise RuntimeError(f"never requested: {left}")


def test_each_request_is_made() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with requests() as left:
        assert left.pop(0) == "/a"
        assert left.pop() == "/b"
P
cat > "$modules/test_exit.py" <<'P'
import os
import threading
from collections.abc import Iterator
from contextlib import contextmanager


@contextmanager
def ends(read: list[int]) -> Iterator[None]:
    yield
    if len(read) < 2:
        os._exit(3)


def test_only_a_replay_ends_itself() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    read: list[int] = []
    with ends(read):
        assert read.append(1) is None
        assert read.append(2) is None
P
for name in test_queue test_raise test_exit; do
  run=$(mktemp -d)
  cp "$modules/$name.py" "$run/"
  printf '[tool.purba]\n' > "$run/pyproject.toml"
  cd "$run" || exit 2
  echo "\$ purba $name.py"
  env --default-signal=INT timeout --foreground --signal=INT --preserve-status 5 "$1" "$name.py" --random-seed 81 2>&1
  echo "exit $?"
  cat "$RAISES"
  : > "$RAISES"
  echo
done
