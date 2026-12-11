"""openfisca-survey-manager's tests/test_add_survey_to_collection.py, ported to oxitest.

The original runs after ``test_write_parquet`` (pytest-order) to read the file
it wrote. Here the test requests the ``parquet_collection`` fixture that does
that write, so it starts from the same file in any order, or alone.
"""

import pandas as pd
from openfisca_survey_manager.input_dataframe_generator import set_table_in_survey
from openfisca_survey_manager.survey_collections import SurveyCollection
from oxitest import Fixtures

from tests.openfisca.__fixtures__ import ParquetCollection


def test_set_table_in_survey_parquet(fx: Fixtures) -> None:
    # `fx`, not `Fixture[ParquetCollection]`: both checkers reject `Fixture[T]` (see NOTES.md).
    written: ParquetCollection = fx.openfisca.parquet_collection
    data_dir = written.location / "openfisca_survey_manager/tests/data_files"
    filepath = data_dir / "test_parquet_collection" / "household.parquet"
    input_dataframe = pd.read_parquet(filepath)
    survey_name = "test_parquet"
    collection = "fake"
    # The library is untyped and pyright infers `str` from its default; it
    # takes a Path, as the original passes one.
    set_table_in_survey(
        input_dataframe,
        entity="foyer",
        period="2023",
        collection=collection,
        survey_name=survey_name,
        config_files_directory=data_dir,  # pyright: ignore[reportArgumentType]
    )

    # Read survey
    survey_collection = SurveyCollection.load(config_files_directory=data_dir, collection=collection)  # pyright: ignore[reportArgumentType]
    survey = survey_collection.get_survey(survey_name)
    table = survey.get_values(table="foyer_2023", ignorecase=True)
    assert len(table) == 4, "the survey table must hold every household of the parquet file"
    assert (table.columns == ["household_id", "rent", "household_weight", "accommodation_size"]).all(), (
        "the survey table must keep the parquet file's columns, in order"
    )
    assert table.household_weight.sum() == 2950, "the survey table must keep the household weights"
