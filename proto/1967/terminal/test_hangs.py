import time


def test_hangs() -> None:
    print("connecting")
    while True:
        try:
            time.sleep(60)
        except KeyboardInterrupt:
            print("caught one", flush=True)
    assert time.time() > 0
