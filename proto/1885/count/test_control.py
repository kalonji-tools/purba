import gc

class C:
    def __init__(self, cycle=False):
        if cycle: self.me = self
    def __del__(self):
        raise RuntimeError("never closed")

def test_natural():
    C()

def test_cycle():
    C(cycle=True)

def test_clean():
    pass
