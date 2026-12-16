import test_fmt
import test_fmt as tf
from purba import case
from test_fmt import test_format
from test_fmt import test_format as fmt


def writer() -> str:
    return "w"


def test_here() -> None:
    got = 1
    assert got == 1


test_alias = test_here

again = case(fmt, n=2)
dotted = case(test_fmt.test_format, n=3)
aliased = case(tf.test_format, n=4)
plain = case(test_format, n=6)
bound = case(test_alias)
writer_case = case(writer, n=2)
lam = case(lambda: None)
# A case with no name of its own gets that line alone, whatever it names.
theirs = [case(fmt, n=5)]
fixed = [case(writer)]
# No import binds the base of this dotted name, so its line names no module.
box = test_fmt
boxed = case(box.test_format, n=7)
# Its name, its case(…) and its test sit on lines of their own.
split = (
    case(
        fmt,
        n=8,
    )
)
