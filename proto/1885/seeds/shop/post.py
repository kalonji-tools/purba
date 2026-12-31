"""Sends words to a server."""


class Connection:
    def __init__(self, host: str) -> None:
        self.host = host
        self.open = True

    def send(self, word: str) -> int:
        print(f"send to {self.host}: {word}")
        return len(word)

    def close(self) -> None:
        self.open = False

    def __del__(self) -> None:
        if self.open:
            raise RuntimeError(f"the connection to {self.host} was never closed")


def announce(word: str) -> int:
    connection = Connection("db-1")
    return connection.send(word)


def whisper(word: str) -> int:
    connection = Connection("db-2")
    sent = connection.send(word.lower())
    connection.close()
    return sent
