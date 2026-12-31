import time

from purba import Checkpoints, Fingerprints


class Stock(Checkpoints[dict, dict], Fingerprints[dict]):
    def open(self):
        return {"pears": 5}

    def checkpoint(self, value, /):
        return dict(value)

    def restore(self, value, mark, /):
        value.clear()
        value.update(mark)

    def fingerprint(self, value, /):
        return dict(value)


def wait_for(fruit):
    while True:
        time.sleep(0.01)
