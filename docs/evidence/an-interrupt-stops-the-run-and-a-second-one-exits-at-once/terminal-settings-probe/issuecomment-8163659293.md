## Probe 4: purba changes the terminal where it has nothing to mend

Head `c8791422`, which adds tests alone to `f3b22482`. `m` is a wheel of `b1f01221`, whose `crates` are the same at `8ce34c2b`. `f` and `gate/v` are a wheel of the code of `f3b22482`. `q` is a wheel of step 6 of the plan, and each `y` is one of `q` with the edit below. The versions are CPython 3.12.15, 3.13.13 and 3.14.4; each `y` and `shells.py` ran on 3.13.13. Linux, bats 1.14.0.

### With the real `less`, and at the prompt of zsh

A bash script runs `purba test_file.py | less`. The probe types `q`, and then one Ctrl-C.

```console
$ python shells.py m3.13/bin/purba less   # 3 times
the echo after purba is on
the echo after purba is on
the echo after purba is on
$ python shells.py gate/v3.13/bin/purba less   # 3 times
the echo after purba is OFF
the echo after purba is OFF
the echo after purba is OFF
$ python shells.py q3.13/bin/purba less   # 3 times
the echo after purba is on
the echo after purba is on
the echo after purba is on
$ python shells.py - prompt
the echo that a background program finds at the prompt of zsh is off
```

### The five tests

Tests 2 and 5 fail on `f3b22482`. Tests 3 and 4 fail only on a mutant.

| mutant | the edit | what fails |
|---|---|---|
| `no-check` | no check for the foreground | tests 3 and 4 |
| `keep-only` | the check for the foreground only as purba starts | test 3 |
| `put-back-only` | that check only as purba puts the settings back | test 4 |
| `mask` | purba blocks SIGTTOU, in place of the check | tests 3 and 4 |

<details><summary>The output of the five tests</summary>

```console
$ bats --tap -f 'pdb puts the settings|a test gave the terminal|changes no setting' tests/interrupt.bats
== m3.12
1..5
not ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
# (in test file tests/interrupt.bats, line 2356)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.411280285 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.411280285 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 2 a first interrupt keeps the settings that a test gave the terminal
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== m3.13
1..5
not ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
# (in test file tests/interrupt.bats, line 2356)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.419280530 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.419280530 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 2 a first interrupt keeps the settings that a test gave the terminal
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== m3.14
1..5
not ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
# (in test file tests/interrupt.bats, line 2356)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.743290490 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.743290490 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 2 a first interrupt keeps the settings that a test gave the terminal
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== f3.12
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
not ok 2 a first interrupt keeps the settings that a test gave the terminal
# (in test file tests/interrupt.bats, line 2368)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'other settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.671288276 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.671288276 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -other settings
# +the same settings
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
not ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2398)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:37.243398078 +0100
# +++ /dev/fd/62	2026-12-28 21:40:37.243398078 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
== f3.13
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
not ok 2 a first interrupt keeps the settings that a test gave the terminal
# (in test file tests/interrupt.bats, line 2368)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'other settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.546284434 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.547284465 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -other settings
# +the same settings
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
not ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2398)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:37.172092157 +0100
# +++ /dev/fd/62	2026-12-28 21:40:37.172543868 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
== f3.14
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
not ok 2 a first interrupt keeps the settings that a test gave the terminal
# (in test file tests/interrupt.bats, line 2368)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'other settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:33.429280838 +0100
# +++ /dev/fd/62	2026-12-28 21:40:33.429280838 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -other settings
# +the same settings
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
ok 4 a purba that started in the background changes no setting at a second interrupt
not ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2398)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:36.982460890 +0100
# +++ /dev/fd/62	2026-12-28 21:40:36.983205966 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
== y-no-check
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
ok 2 a first interrupt keeps the settings that a test gave the terminal
not ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
# (in test file tests/interrupt.bats, line 2378)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:44.162610785 +0100
# +++ /dev/fd/62	2026-12-28 21:40:44.163610816 +0100
# @@ -1,2 +1,2 @@
# -purba ended by SIGTERM
# +purba stopped by SIGTTOU
#  the same settings
not ok 4 a purba that started in the background changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2388)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:45.517652445 +0100
# +++ /dev/fd/62	2026-12-28 21:40:45.518652476 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== y-keep-only
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
ok 2 a first interrupt keeps the settings that a test gave the terminal
not ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
# (in test file tests/interrupt.bats, line 2378)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:44.732628310 +0100
# +++ /dev/fd/62	2026-12-28 21:40:44.732628310 +0100
# @@ -1,2 +1,2 @@
# -purba ended by SIGTERM
# +purba stopped by SIGTTOU
#  the same settings
ok 4 a purba that started in the background changes no setting at a second interrupt
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== y-put-back-only
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
ok 2 a first interrupt keeps the settings that a test gave the terminal
ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
not ok 4 a purba that started in the background changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2388)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:46.084669878 +0100
# +++ /dev/fd/62	2026-12-28 21:40:46.084669878 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
== y-mask
1..5
ok 1 a second interrupt at the prompt of pdb puts the settings of the terminal back
ok 2 a first interrupt keeps the settings that a test gave the terminal
not ok 3 a second interrupt ends a purba that moved to the background, and changes no setting
# (in test file tests/interrupt.bats, line 2378)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:44.899633444 +0100
# +++ /dev/fd/62	2026-12-28 21:40:44.899633444 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
not ok 4 a purba that started in the background changes no setting at a second interrupt
# (in test file tests/interrupt.bats, line 2388)
#   `diff -u <(printf '%s\n' 'purba ended by SIGTERM' 'the same settings') <(echo "${output}")' failed
# --- /dev/fd/63	2026-12-28 21:40:46.142671661 +0100
# +++ /dev/fd/62	2026-12-28 21:40:46.143671691 +0100
# @@ -1,2 +1,2 @@
#  purba ended by SIGTERM
# -the same settings
# +other settings
ok 5 a purba whose stdout is no terminal changes no setting at a second interrupt
```

</details>

<details><summary>The four mutants, each as a diff from step 6</summary>

```diff
--- the-change
+++ no-check
@@ -409,2 +409,3 @@
 /// Whether purba is in the foreground of the terminal on stdin.
+#[allow(dead_code)]
 fn in_foreground() -> bool {
@@ -423,3 +424,3 @@
         let mut settings = std::mem::zeroed::<libc::termios>();
-        if in_foreground()
+        if true
             && libc::isatty(libc::STDOUT_FILENO) == 1
@@ -435,5 +436,3 @@
 fn put_back_terminal() {
-    if let Some(settings) = TERMINAL.get()
-        && in_foreground()
-    {
+    if let Some(settings) = TERMINAL.get() {
         // SAFETY: `tcsetattr` only reads `settings`.

--- the-change
+++ keep-only
@@ -435,5 +435,3 @@
 fn put_back_terminal() {
-    if let Some(settings) = TERMINAL.get()
-        && in_foreground()
-    {
+    if let Some(settings) = TERMINAL.get() {
         // SAFETY: `tcsetattr` only reads `settings`.

--- the-change
+++ put-back-only
@@ -423,3 +423,3 @@
         let mut settings = std::mem::zeroed::<libc::termios>();
-        if in_foreground()
+        if true
             && libc::isatty(libc::STDOUT_FILENO) == 1

--- the-change
+++ mask
@@ -409,2 +409,3 @@
 /// Whether purba is in the foreground of the terminal on stdin.
+#[allow(dead_code)]
 fn in_foreground() -> bool {
@@ -423,3 +424,3 @@
         let mut settings = std::mem::zeroed::<libc::termios>();
-        if in_foreground()
+        if true
             && libc::isatty(libc::STDOUT_FILENO) == 1
@@ -435,5 +436,4 @@
 fn put_back_terminal() {
-    if let Some(settings) = TERMINAL.get()
-        && in_foreground()
-    {
+    change_mask(libc::SIG_BLOCK, &[libc::SIGTTOU]);
+    if let Some(settings) = TERMINAL.get() {
         // SAFETY: `tcsetattr` only reads `settings`.

```

</details>

<details><summary><code>shells.py</code></summary>

```python
"""shells.py <purba> <what>: starts purba from an interactive zsh, or from a bash script, in a terminal of its own.

less    a bash script runs `purba test_file.py | less`. Types q once the test runs, and then one Ctrl-C.
        Says whether the echo is on after purba.
prompt  zsh runs a program in the background that waits 1 s, and then reads the settings of the terminal.
        Says whether the echo is on there.
"""

import os
import pathlib
import pty
import select
import signal
import sys
import tempfile
import termios
import time

purba, what = sys.argv[1:]
folder = pathlib.Path(tempfile.mkdtemp(prefix="shells-", dir=os.environ["RUNS"]))
(folder / "pyproject.toml").write_text("[tool.purba]\n")
(folder / "test_file.py").write_text(
    "import time\n\n\ndef test_a():\n    x = 1\n    time.sleep(2)\n    print('\\n'.join(map(str, range(300))), flush=True)\n"
    "    open('marker', 'w').close()\n    time.sleep(60)\n    assert x == 1\n"
)
(folder / ".zshrc").write_text("")
(folder / "late.py").write_text(
    "import termios, time\ntime.sleep(1)\n"
    "open('said', 'w').write('on' if termios.tcgetattr(0)[3] & termios.ECHO else 'off')\n"
)
(folder / "task").write_text(f"trap : INT\n{purba} test_file.py | less\nsleep 60\n")
shell, terminal = pty.fork()
if shell == 0:
    os.chdir(folder)
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    os.environ.update(TERM="xterm", HOME=str(folder), LESS="")
    program = ["bash", "./task"] if what == "less" else ["zsh", "-i"]
    os.execvp(program[0], program)


def reads(seconds: float, name: str = "") -> None:
    end = time.monotonic() + seconds
    while time.monotonic() < end and not (name and (folder / name).exists()):
        if select.select([terminal], [], [], 0.02)[0]:
            os.read(terminal, 65536)


if what == "less":
    reads(20, "marker")
    reads(0.5)
    os.write(terminal, b"q")
    reads(0.5)
    os.write(terminal, b"\x03")
    reads(2)
    print("the echo after purba is", "on" if termios.tcgetattr(terminal)[3] & termios.ECHO else "OFF")
else:
    reads(1)
    os.write(terminal, f"{sys.executable} late.py &\r".encode())
    reads(5, "said")
    print("the echo that a background program finds at the prompt of zsh is", (folder / "said").read_text())
os.kill(shell, signal.SIGKILL)
```

</details>

Assisted-by: Claude:claude-opus-5-6
