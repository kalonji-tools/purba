"""A call that gives a warning which a library's own filter hides, after the import."""

import numpy as np


def test_scipy() -> None:
    import scipy.sparse

    got = (scipy.sparse.csr_matrix([[1, 0], [0, 2]]) @ np.matrix([[1], [1]])).tolist()
    assert got == [[1], [2]]


def test_requests() -> None:
    import requests

    try:
        import urllib3.contrib.socks

        got = "socks"
    except ImportError:
        got = "no socks"
    assert got == "no socks"


def test_litellm_field() -> None:
    import litellm
    from pydantic import BaseModel

    class Reply(BaseModel):
        model_dump_kind: str

    got = Reply(model_dump_kind="a").model_dump_kind
    assert got == "a"


def test_litellm_fields_of_an_instance() -> None:
    import litellm
    from pydantic import BaseModel

    class Reply(BaseModel):
        kind: str

    got = list(Reply(kind="a").model_fields)
    assert got == ["kind"]


def test_litellm_read_only() -> None:
    import litellm
    from pydantic import BaseModel
    from typing_extensions import ReadOnly, TypedDict

    class Row(TypedDict):
        kind: ReadOnly[str]

    class Reply(BaseModel):
        row: Row

    got = Reply(row={"kind": "a"}).row["kind"]
    assert got == "a"


def test_bleach() -> None:
    import bleach
    from bleach._vendor.html5lib.filters import sanitizer

    got = list(sanitizer.Filter([]).source)
    assert got == []
