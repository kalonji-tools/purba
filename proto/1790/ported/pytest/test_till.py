from shop.till import Till


def test_a_till_closes(till: Till) -> None:
    till.add(5)
    till.close()

    assert till.state() == "closed"
