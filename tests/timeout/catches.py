import time

with open("../loads", "a") as loads:
    loads.write(f"{__name__}\n")
try:
    time.sleep(20)
except KeyboardInterrupt:
    pass
