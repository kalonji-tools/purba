from shop.labels import label


def test_the_label_of_a_mug() -> None:
    path = label("mug")
    assert path.read_text() == "MUG"


def test_the_label_of_a_cup() -> None:
    path = label("cup")
    assert path.read_text() == "CUP"


def test_the_label_of_a_jug() -> None:
    path = label("jug")
    assert path.read_text() == "JUG"


def test_the_label_of_a_pan() -> None:
    path = label("pan")
    assert path.read_text() == "PAN"


def test_the_label_of_a_pot() -> None:
    path = label("pot")
    assert path.read_text() == "POT"


def test_the_label_of_a_lid() -> None:
    path = label("lid")
    assert path.read_text() == "LID"


def test_the_label_of_a_tray() -> None:
    path = label("tray")
    assert path.read_text() == "TRAY"


def test_the_label_of_a_fork() -> None:
    path = label("fork")
    assert path.read_text() == "FORK"


def test_the_label_of_a_dish() -> None:
    path = label("dish")
    assert path.read_text() == "DISH"


def test_the_label_of_a_bowl() -> None:
    path = label("bowl")
    assert path.read_text() == "BOWL"
