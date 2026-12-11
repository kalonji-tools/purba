"""openfisca-survey-manager's tests/test_write_parquet.py, ported to oxitest.

The write itself is the ``parquet_collection`` fixture in ``__fixtures__.py``,
because ``test_add_survey_to_collection`` starts from the same files.
"""

import pandas as pd
from oxitest import Fixtures

from tests.openfisca.__fixtures__ import ParquetCollection


class TestWriteParquet:
    def test_write_parquet_one_file_per_entity(self, fx: Fixtures) -> None:
        # `fx`, not `Fixture[ParquetCollection]`: both checkers reject `Fixture[T]` (see NOTES.md).
        written: ParquetCollection = fx.openfisca.parquet_collection
        data_dir = written.location / "openfisca_survey_manager" / "tests" / "data_files" / "test_parquet_collection"
        df2 = pd.read_parquet(data_dir / "person.parquet")
        assert written.person.equals(df2), "a frame written to parquet must read back unchanged"
