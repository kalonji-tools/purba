from pathlib import Path

import pandas as pd
import pytest

from openfisca_survey_manager.input_dataframe_generator import set_table_in_survey
from openfisca_survey_manager.paths import openfisca_survey_manager_location
from openfisca_survey_manager.survey_collections import SurveyCollection


@pytest.mark.order(after="test_write_parquet.py::TestWriteParquet::test_write_parquet_one_file_per_entity")
def test_set_table_in_survey_parquet():
    data_dir = Path(openfisca_survey_manager_location) / "openfisca_survey_manager/tests/data_files"
    filepath = data_dir / "test_parquet_collection" / "household.parquet"
    input_dataframe = pd.read_parquet(filepath)
    survey_name = "test_parquet"
    collection = "fake"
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
    assert (table.columns == ["household_id", "rent", "household_weight", "accommodation_size"]).all()
    assert table.household_weight.sum() == 2950
