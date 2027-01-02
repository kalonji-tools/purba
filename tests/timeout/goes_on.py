import time

with open("../loads", "a") as loads:
    loads.write(f"{__name__}\n")
while True:
    try:
        time.sleep(20)
    except BaseException:
        pass
