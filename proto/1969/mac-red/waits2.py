"""waits2.py: how often `waitid` with WEXITED and WNOWAIT returns in a second while only the child is stopped."""
import os
import signal
import threading
import time

ENDED = (os.CLD_EXITED, os.CLD_KILLED, os.CLD_DUMPED)


def run(name, take) -> None:
    sleeper = os.fork()
    if sleeper == 0:
        time.sleep(30)
        os._exit(0)
    gave = []

    def waits() -> None:
        while True:
            met = os.waitid(os.P_PID, sleeper, os.WEXITED | os.WNOWAIT)
            gave.append((met.si_code, met.si_status))
            if met.si_code in ENDED:
                return
            take(sleeper)

    waiter = threading.Thread(target=waits)
    waiter.start()
    for turn in range(2):
        time.sleep(0.3)
        os.kill(sleeper, signal.SIGTSTP)
        time.sleep(1)
        print(f"   {name}: after stop {turn + 1}, {len(gave)} returns, {sorted(set(gave))}")
        os.kill(sleeper, signal.SIGCONT)
        time.sleep(0.3)
        print(f"   {name}: after SIGCONT, {len(gave)} returns, {sorted(set(gave))}")
    met = os.waitid(os.P_PID, sleeper, os.WEXITED | os.WNOWAIT | os.WNOHANG)
    print(f"   {name}: with WNOHANG, while it runs: {met}")
    os.kill(sleeper, signal.SIGKILL)
    waiter.join(5)
    print(f"   {name}: after SIGKILL, {len(gave)} returns, the last is {gave[-1:]}; waitpid {os.waitpid(sleeper, 0)[1]}")


run("waits again", lambda pid: time.sleep(0.01))
run("takes the stop with waitid", lambda pid: os.waitid(os.P_PID, pid, os.WSTOPPED | os.WNOHANG))
run("takes the stop with waitpid", lambda pid: os.waitpid(pid, os.WUNTRACED | os.WNOHANG))
