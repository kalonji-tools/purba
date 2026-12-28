import os, pathlib, pty, select, signal, sys, time
folder = pathlib.Path.cwd()
(folder / "seen").unlink(missing_ok=True)
pid, fd = pty.fork()
if not pid:
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    os.execv(sys.argv[1], sys.argv[1:])
text, start, sent = b"", time.time(), False
while time.time() - start < 12:
    if select.select([fd], [], [], 0.05)[0]:
        try:
            text += os.read(fd, 65536)
        except OSError:
            break
    if not sent and time.time() - start > 3:
        print("while the prompt waits:", (folder / "seen").read_text().split())
        os.write(fd, b"c\n"); sent = True
print(text.decode().replace("\r", ""))
