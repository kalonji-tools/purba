import os


def exit_code(code):
    pid = os.fork()
    if pid == 0:
        os._exit(code)
    return os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])


def wait_for(pid):
    if pid:
        os.waitpid(pid, 0)
