import pdb


def test_post_mortem() -> None:
    for word in ("one", "two"):
        try:
            int(word)
        except ValueError as error:
            print("caught", word)
            pdb.post_mortem(error.__traceback__)
    assert 1 == 1
