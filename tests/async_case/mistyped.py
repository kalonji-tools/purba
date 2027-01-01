from own import double
from purba import case, use


async def test_mistyped(text: str = use(double, number=1)) -> None: ...


mistyped = case(test_mistyped, text=1)
