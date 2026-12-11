"""Port of openfisca-survey-manager's tests/openfisca/test_add_survey_to_collection.py, cut to its
one test (AGPL-3.0, see LICENSE.openfisca). It starts from the stage one_file_per_entity of
test_write_parquet.py, where pytest-order ran it after that test."""

from pathlib import Path

import pandas as pd
from cases import use, warns

from openfisca_survey_manager.input_dataframe_generator import set_table_in_survey
from openfisca_survey_manager.paths import openfisca_survey_manager_location
from openfisca_survey_manager.survey_collections import SurveyCollection
from test_write_parquet import one_file_per_entity


def test_set_table_in_survey_parquet(parquet_dir: str = use(one_file_per_entity)) -> None:
    data_dir = Path(openfisca_survey_manager_location) / "openfisca_survey_manager/tests/data_files"
    filepath = Path(parquet_dir) / "household.parquet"
    input_dataframe = pd.read_parquet(filepath)
    survey_name = "test_parquet"
    collection = "fake"
    # the form fails a case on a warning it does not expect: pandas warns in the library's to_hdf call
    with warns(FutureWarning, match=r"arguments of to_hdf .* will be keyword-only"):
        set_table_in_survey(
            input_dataframe,
            entity="foyer",
            period="2023",
            collection=collection,
            survey_name=survey_name,
            config_files_directory=data_dir,
        )

    # Read survey
    survey_collection = SurveyCollection.load(config_files_directory=data_dir, collection=collection)
    survey = survey_collection.get_survey(survey_name)
    table = survey.get_values(table="foyer_2023", ignorecase=True)
    assert len(table) == 4
    assert list(table.columns) == ["household_id", "rent", "household_weight", "accommodation_size"]
    assert table.household_weight.sum().item() == 2950
