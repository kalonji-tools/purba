import os, pty, select, signal, sys, time
child, terminal = pty.fork()
if child == 0:
    signal.signal(signal.SIGINT, signal.SIG_DFL)  # a background job ignores it
    os.execvp(sys.argv[1], sys.argv[1:])
shown, sent = b"", False
while select.select([terminal], [], [], 4)[0]:
    try:
        read = os.read(terminal, 65536)
    except OSError:
        break
    if not read: break
    shown += read
    if b"(Pdb) " in shown and not sent:
        sent = True; time.sleep(0.5); start = time.monotonic(); os.write(terminal, b"\x03"); time.sleep(0.5); os.write(terminal, b"c\n")
print(shown.decode().replace("\r\n", "\n")); got, status = os.waitpid(child, os.WNOHANG)
if not got:
    import subprocess
    print("HANGS", subprocess.run(["ps", "-o", "pid,ppid,stat,wchan:30,args", "-s", str(child)], capture_output=True, text=True).stdout)
    os.killpg(child, signal.SIGKILL); sys.exit(9)
print(f"-- {os.waitstatus_to_exitcode(status)} after {time.monotonic() - start:.2f} s")
