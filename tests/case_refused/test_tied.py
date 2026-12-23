from purba import case


def test_tied(user2: str, user3: str, user1: str) -> None:
    assert user1 == "c"


tied = case(test_tied, user2="a", user3="b", user1="c", user4="d")
