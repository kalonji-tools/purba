import pdb


def ask() -> None:
    print("the hook heard", input("name? "))


def wraps() -> None:
    pdb.set_trace()


def mixed() -> None:
    print("the hook starts nothing")
