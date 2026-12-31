"""What makes purba replay: a thread is alive at the first expectation."""
import threading


def replays() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
