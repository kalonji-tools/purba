from shop.post import announce, whisper


def test_announces_a_word() -> None:
    sent = announce("Hello")
    assert sent == 5


def test_whispers_a_word() -> None:
    sent = whisper("Hi")
    assert sent == 2
