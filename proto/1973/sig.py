"""sig.py <signals> <at> <command>...: runs <command>, sends each signal to purba alone at its second, prints what it gave.
<signals> is such as INT,INT and <at> such as 0.8,1.4. GROUP=1 sends each to the whole process group."""
import os, signal, subprocess, sys, time
names, at, *command = sys.argv[1:]
start = time.monotonic()
run = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True,
                       preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
for name, when in zip(names.split(","), at.split(",")):
    time.sleep(max(0, float(when) - (time.monotonic() - start)))
    send = os.killpg if os.environ.get("GROUP") else os.kill
    send(run.pid, getattr(signal, "SIG" + name)); last = time.monotonic()
out = run.communicate(timeout=40)[0]
print(out + f"-- exit {run.returncode}, {time.monotonic() - last:.2f} s after the last signal")
time.sleep(0.3)
left = subprocess.run(["pgrep", "-s", str(run.pid), "-a"], capture_output=True, text=True).stdout
print("-- left:", left or "none")
