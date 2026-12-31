"""Adds up the sizes of the pictures that are still in use."""

import weakref


class Picture:
    def __init__(self, name: str, size: int) -> None:
        self.name = name
        self.size = size


class Album:
    def __init__(self) -> None:
        self.sizes: dict[str, int] = {}
        self.watched: list[weakref.ref[Picture]] = []

    def add(self, picture: Picture) -> None:
        name = picture.name

        def forget(_: object) -> None:
            del self.sizes[name]

        self.sizes[name] = picture.size
        self.watched.append(weakref.ref(picture, forget))


def biggest(album: Album, pictures: list[Picture]) -> int:
    for picture in pictures:
        album.add(picture)
    return max(album.sizes.values())
