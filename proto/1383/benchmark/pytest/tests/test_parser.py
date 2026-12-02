"""dateutil's tests/test_parser.py, cut to one test of TestParseUnimplementedCases.

Apache-2.0 / BSD-3-Clause, dateutil/dateutil@a78cbd81: see LICENSE.dateutil.
The mark is strict here, `strict=True`; dateutil's own mark is `@pytest.mark.xfail`.
"""

from datetime import datetime

import pytest

from dateutil.parser import parse


class TestParseUnimplementedCases:
    @pytest.mark.xfail(strict=True)
    def test_extraneous_numerical_content(self):
        # ref: https://github.com/dateutil/dateutil/issues/1029
        # parser interprets price and percentage as parts of the date
        dstr = "£14.99 (25% off, until April 20)"
        res = parse(dstr, fuzzy=True, default=datetime(2000, 1, 1))
        expected = datetime(2000, 4, 20)
        assert res == expected
