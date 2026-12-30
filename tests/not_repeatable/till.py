import os


# Raises from its second run on, since no run removes the lock.
def open_till() -> int:
    os.mkdir("till.lock")
    return 0


def close_till() -> int:
    try:
        os.mkdir("closed.lock")
    except FileExistsError as err:
        err.add_note("the till of an earlier run is closed")
        raise
    return 0
