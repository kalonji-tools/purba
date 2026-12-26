import asyncio


async def pick(flag: bool) -> int:
    if flag:
        return 1
    return 2


async def many() -> int:
    got = await asyncio.gather(*(pick(True) for _ in range(200)))
    return sum(got)


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_00() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_01() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_02() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_03() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_04() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_05() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_06() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_07() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_08() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_09() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_10() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_11() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_12() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_13() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_14() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_15() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_16() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_17() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_18() -> None:
    got = asyncio.run(many())
    assert got == 200


# purba: suppress[second-path] the probe measures the watch, not the rule
def test_19() -> None:
    got = asyncio.run(many())
    assert got == 200
