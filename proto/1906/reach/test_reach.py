import secrets
import sqlite3
import uuid

import duckdb
import networkx as nx
import numpy as np
import pandas as pd
import polars as pl
import scipy.stats
from say import hold, say
from sklearn.model_selection import train_test_split


def test_reach() -> None:
    hold()
    numbers = list(range(1000))
    say("scipy.stats", "norm.rvs()", float(scipy.stats.norm.rvs()))
    say("pandas", "DataFrame.sample()", pd.DataFrame({"n": numbers}).sample(3).n.tolist())
    say("scikit-learn", "train_test_split()", train_test_split(numbers, test_size=3)[1])
    say("networkx", "gnp_random_graph()", len(nx.gnp_random_graph(60, 0.5).edges))
    say("numpy", "SeedSequence()", np.random.SeedSequence().entropy)
    say("polars", "DataFrame.sample()", pl.DataFrame({"n": numbers}).sample(3)["n"].to_list())
    say("polars", "Series.shuffle()", pl.Series(numbers).shuffle()[:3].to_list())
    say("duckdb", "random()", duckdb.sql("select random()").limit(1).fetchall()[0][0])
    say("sqlite3", "random()", sqlite3.connect(":memory:").execute("select random()").fetchone()[0])
    say("secrets", "token_hex()", secrets.token_hex(4))
    got = say("uuid", "uuid4()", uuid.uuid4().hex)
    assert got != ""
    assert got != "x"
