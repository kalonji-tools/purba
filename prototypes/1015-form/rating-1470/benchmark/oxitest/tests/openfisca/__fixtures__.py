"""Fixtures for the openfisca-survey-manager tests in this directory.

Ported from openfisca-survey-manager (AGPL-3.0, see LICENSE.openfisca). In the
original, ``test_add_survey_to_collection`` reads the ``household.parquet``
that ``test_write_parquet`` wrote, and pytest-order runs it second. oxitest has
no ordering mark, so the write moved here, into one package-lifetime fixture:
it is built once per run, inside whichever of the two tests comes first, and
both tests start from the files it wrote (see NOTES.md).
"""

from dataclasses import dataclass
from pathlib import Path

import oxitest as oxi
import pandas as pd
from openfisca_survey_manager.paths import openfisca_survey_manager_location


@dataclass(frozen=True)
class ParquetCollection:
    """What ``test_write_parquet`` wrote, and where.

    A dataclass, not a bare ``Path``: a package-lifetime value reaches the test
    inside a ``FrozenProxy``, which does not forward ``/`` (see NOTES.md).
    """

    location: Path  # openfisca_survey_manager_location
    person: pd.DataFrame


@oxi.fixture(lifetime="package")
def parquet_collection() -> ParquetCollection:
    """Write one parquet file per entity, where ``test_write_parquet`` did."""
    location = Path(openfisca_survey_manager_location)
    data_dir = location / "openfisca_survey_manager" / "tests" / "data_files" / "test_parquet_collection"
    data_dir.mkdir(parents=True, exist_ok=True)
    household = pd.DataFrame(
        {
            "household_id": [1, 2, 3, 4],
            "rent": [1100, 2200, 3_000, 4_000],
            "household_weight": [550, 1500, 700, 200],
            "accommodation_size": [50, 100, 150, 200],
        }
    )
    household.to_parquet(data_dir / "household.parquet")
    person = pd.DataFrame(
        {
            "person_id": [11, 22, 33, 44, 55],
            "household_id": [1, 1, 2, 3, 4],
            "salary": [1300, 20, 3400, 4_000, 5_000],
            "person_weight": [500, 50, 1500, 700, 200],
            "household_role_index": [0, 1, 0, 0, 0],
        }
    )
    person.to_parquet(data_dir / "person.parquet")
    return ParquetCollection(location=location, person=person)
