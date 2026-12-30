import sys, time, warnings
def hot(n):
    start = time.perf_counter()
    for _ in range(n):
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
    return (time.perf_counter() - start) / n * 1e6
