"""Port of openfisca-survey-manager's tests/openfisca/test_write_parquet.py and
tests/openfisca/test_add_survey_to_collection.py (AGPL-3.0-or-later).

The second test starts from the files that the first writes, so the first is a stage and both sit
in this one module: a pipeline sits in one module."""

import os
from pathlib import Path

import pandas as pd
from cases import case, use, warns
from openfisca_survey_manager.input_dataframe_generator import set_table_in_survey
from openfisca_survey_manager.paths import openfisca_survey_manager_location
from openfisca_survey_manager.survey_collections import SurveyCollection

# ── test_write_parquet.py ─────────────────────────


def test_write_parquet_one_file_per_entity() -> Path:
    data_dir = os.path.join(
        openfisca_survey_manager_location,
        "openfisca_survey_manager",
        "tests",
        "data_files",
        "test_parquet_collection",
    )
    os.makedirs(data_dir, exist_ok=True)
    df = pd.DataFrame(
        {
            "household_id": [1, 2, 3, 4],
            "rent": [1100, 2200, 3_000, 4_000],
            "household_weight": [550, 1500, 700, 200],
            "accommodation_size": [50, 100, 150, 200],
        }
    )
    filepath = os.path.join(data_dir, "household.parquet")
    df.to_parquet(filepath)
    df = pd.DataFrame(
        {
            "person_id": [11, 22, 33, 44, 55],
            "household_id": [1, 1, 2, 3, 4],
            "salary": [1300, 20, 3400, 4_000, 5_000],
            "person_weight": [500, 50, 1500, 700, 200],
            "household_role_index": [0, 1, 0, 0, 0],
        }
    )
    filepath = os.path.join(data_dir, "person.parquet")
    df.to_parquet(filepath)
    df2 = pd.read_parquet(filepath)
    assert df.equals(df2) is True
    return openfisca_survey_manager_location


one_file_per_entity = case(test_write_parquet_one_file_per_entity)


# ── test_add_survey_to_collection.py ──────────────


def test_set_table_in_survey_parquet(location: Path = use(one_file_per_entity)) -> None:
    data_dir = Path(location) / "openfisca_survey_manager/tests/data_files"
    filepath = data_dir / "test_parquet_collection" / "household.parquet"
    input_dataframe = pd.read_parquet(filepath)
    survey_name = "test_parquet"
    collection = "fake"
    # a warning the test does not expect fails the case: pandas warns in openfisca's tables.py
    with warns(FutureWarning, match=r"all arguments of to_hdf except for the argument 'path_or_buf'"):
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
    assert int(table.household_weight.sum()) == 2950
