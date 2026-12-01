from dateutil.parser._parser import _ymd

# The original is one test that checks four states in turn; purba's
# [assert-before-expectation] makes each state a test of its own.


# purba: tag[smoke]
def test_YMD_could_be_day_with_month():
    ymd = _ymd('foo bar 124 baz')

    ymd.append(2, 'M')
    assert ymd.has_month is True
    assert not ymd.has_year
    assert ymd.could_be_day(4) is True
    assert not ymd.could_be_day(-6)
    assert not ymd.could_be_day(32)
    # Assumes leap year
    assert ymd.could_be_day(29) is True


# purba: tag[smoke]
def test_YMD_could_be_day_with_month_and_year():
    ymd = _ymd('foo bar 124 baz')
    ymd.append(2, 'M')

    ymd.append(1999)
    assert ymd.has_year is True
    assert not ymd.could_be_day(29)


# purba: tag[smoke]
def test_YMD_could_be_day_with_month_year_and_day():
    ymd = _ymd('foo bar 124 baz')
    ymd.append(2, 'M')
    ymd.append(1999)

    ymd.append(16, 'D')
    assert ymd.has_day is True
    assert not ymd.could_be_day(1)


# purba: tag[smoke]
def test_YMD_could_be_day_with_year():
    ymd = _ymd('foo bar 124 baz')
    ymd.append(1999)
    assert ymd.could_be_day(31) is True
