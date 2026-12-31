# shellcheck shell=bash

# Runs <command> in a terminal of its own, and types the next of the words <typed> at each
# prompt, `(Pdb) ` or `name? `, after PAUSE seconds. It prints what the terminal shows, and
# exits as <command> does. When the terminal shows nothing for 30 seconds, it kills <command>.
#
#   typing <typed> <command>...
typing() {
  local purba
  purba=$(command -v purba)
  TERM=dumb "${purba%/*}/python" - "$@" <<'PY'
import os, pty, select, signal, sys, time

typed, *command = sys.argv[1:]
typed = typed.split()
child, terminal = pty.fork()
if child == 0:
    os.execvp(command[0], command)
shown, prompts = b"", 0
while True:
    if not select.select([terminal], [], [], 30)[0]:
        os.kill(child, signal.SIGKILL)
    try:
        read = os.read(terminal, 65536)
    except OSError:  # Linux raises EIO at the end, and macOS reads nothing.
        break
    if not read:
        break
    shown += read
    if typed and shown.count(b"(Pdb) ") + shown.count(b"name? ") > prompts:
        prompts += 1
        time.sleep(float(os.environ.get("PAUSE", 0)))
        os.write(terminal, typed.pop(0).encode() + b"\n")
_, status = os.waitpid(child, 0)
sys.stdout.write(shown.decode().replace("\r\n", "\n"))
sys.exit(os.waitstatus_to_exitcode(status))
PY
}
