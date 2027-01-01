import asyncio


async def reads() -> int:
    return 1


async def waits(box: object) -> None:
    await asyncio.sleep(60)
    print(box)


async def forgets() -> None:
    work = reads()
    await asyncio.sleep(60)
    print(work)


# The coroutine, in `lists` lists, the one in the other.
def nests(lists: int) -> object:
    box: object = reads()
    for _ in range(lists):
        box = [box]
    return box


# The coroutine, and `rows` rows after it. Python visits a list from its end.
def queues(rows: int) -> list[object]:
    return [reads(), *([row] for row in range(rows))]
