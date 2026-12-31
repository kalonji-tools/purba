import time


def send(report):
    time.sleep(300)


def send_until_it_works(report):
    while True:
        try:
            send(report)
        except:  # noqa: E722
            pass
