import os
from contextlib import suppress

from purba import use
from stocks import Jobs, Queue


# The child has no child to wait for, and runs the rest of the test too.
def fork_and_wait() -> None:
    with suppress(ChildProcessError):
        os.waitpid(os.fork(), 0)


def test_forks(jobs: Queue = use(Jobs)) -> None:
    jobs.put("mail")
    fork_and_wait()
    assert jobs.items() == ["mail"]
