"""A usual call of each library that hides a warning as it loads."""


def test_numpy() -> None:
    import numpy as np

    got = np.linspace(0, 1, 3).tolist()
    assert got == [0.0, 0.5, 1.0]


def test_pandas() -> None:
    import pandas as pd

    got = pd.DataFrame({"a": [1, 1, 2], "b": [1, 2, 3]}).groupby("a").sum()["b"].tolist()
    assert got == [3, 3]


def test_sklearn() -> None:
    from sklearn.linear_model import LinearRegression

    got = LinearRegression().fit([[0], [1]], [0, 1]).predict([[2]]).round().tolist()
    assert got == [2.0]


def test_scipy_sparse() -> None:
    from scipy.sparse import csr_matrix

    got = csr_matrix([[1, 0], [0, 2]]).sum(axis=0).tolist()
    assert got == [[1, 2]]


def test_requests() -> None:
    import requests

    got = requests.Request("GET", "http://a.b/c").prepare().url
    assert got == "http://a.b/c"


def test_boto3() -> None:
    import boto3

    got = boto3.client("s3", region_name="us-east-1").meta.region_name
    assert got == "us-east-1"


def test_bleach() -> None:
    import bleach

    got = bleach.clean("<script>x</script><b>y</b>")
    assert got == "&lt;script&gt;x&lt;/script&gt;<b>y</b>"


def test_litellm() -> None:
    import litellm

    got = litellm.token_counter(model="gpt-4o", text="hello world")
    assert got == 2


def test_sympy() -> None:
    import sympy

    got = str(sympy.diff(sympy.Symbol("x") ** 2))
    assert got == "2*x"


def test_deepdiff() -> None:
    import deepdiff

    got = dict(deepdiff.DeepDiff({"a": 1}, {"a": 1}))
    assert got == {}


def test_langchain() -> None:
    from langchain_core.prompts import PromptTemplate

    got = PromptTemplate.from_template("hi {name}").format(name="ann")
    assert got == "hi ann"
