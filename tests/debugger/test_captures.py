import os

from purba import case


def written(stream: int) -> str:
    read, write = os.pipe()
    saved = os.dup(stream)
    os.dup2(write, stream)
    os.close(write)
    os.write(stream, b"to the pipe")
    breakpoint()
    os.dup2(saved, stream)
    os.close(saved)
    with open(read) as text:
        return text.read()


def test_reads_what_it_wrote(stream: int) -> None:
    got = written(stream)
    assert got == "to the pipe"


stdout = case(test_reads_what_it_wrote, stream=1)
stderr = case(test_reads_what_it_wrote, stream=2)
