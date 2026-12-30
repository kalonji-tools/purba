from shop.log import note


def test_a_note_starts_a_new_log() -> None:
    lines = note("Tea went out.")
    assert lines == 1
