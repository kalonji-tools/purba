import signal, subprocess, sys
p = subprocess.run([sys.argv[1], sys.argv[2], "--random-seed", "7"], start_new_session=True,
    preexec_fn=lambda: (signal.signal(signal.SIGINT, signal.SIG_DFL), signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})))
print("exit", p.returncode)
