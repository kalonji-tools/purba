from good import pool, test_one
from purba import case, use

async def test_bad(n: int = use(pool)) -> None: ...
two = case(test_one, "x")
