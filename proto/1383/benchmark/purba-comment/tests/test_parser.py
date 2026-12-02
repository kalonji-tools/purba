"""dateutil's tests/test_parser.py, cut to one test of TestParseUnimplementedCases.

Apache-2.0 / BSD-3-Clause, dateutil/dateutil@a78cbd81: see LICENSE.dateutil.
"""

from datetime import datetime

from dateutil.parser import parse


# TestParseUnimplementedCases.test_extraneous_numerical_content, at the top level:
# purba calls no method of a class.
# purba: known_failure[dateutil #1029: parser interprets price and percentage as parts of the date]
def test_extraneous_numerical_content():
    # ref: https://github.com/dateutil/dateutil/issues/1029
    # parser interprets price and percentage as parts of the date
    dstr = "£14.99 (25% off, until April 20)"
    res = parse(dstr, fuzzy=True, default=datetime(2000, 1, 1))
    # expected = datetime(2000, 4, 20), as text inline: purba's expected value is a literal.
    assert res.isoformat() == "2000-04-20T00:00:00"
