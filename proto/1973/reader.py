"""Runs purba, reads the first line of its stdout, and closes the pipe."""
import subprocess, sys, time
run = subprocess.Popen(sys.argv[1:], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
print("read:", run.stdout.readline().strip()); start = time.monotonic(); run.stdout.close()
print("stderr:", run.stderr.read().strip()); print(f"exit {run.wait()} {time.monotonic() - start:.2f} s later")
