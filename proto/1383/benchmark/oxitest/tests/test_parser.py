"""dateutil's tests/test_parser.py::TestParseUnimplementedCases::test_extraneous_numerical_content, ported to oxitest.

Apache-2.0 / BSD-3-Clause, dateutil/dateutil@a78cbd81: see LICENSE.dateutil.
"""

from datetime import datetime

import oxitest as oxi
from dateutil.parser import parse


@oxi.mark.xfail(reason="the parser reads a price and a percentage as parts of the date", strict=True)
def test_extraneous_numerical_content():
    # ref: https://github.com/dateutil/dateutil/issues/1029
    dstr = "£14.99 (25% off, until April 20)"
    res = parse(dstr, fuzzy=True, default=datetime(2000, 1, 1))
    expected = datetime(2000, 4, 20)
    assert res == expected, "the date is April 20 of the default year"
