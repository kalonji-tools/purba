"""activesoup's tests/test_forms.py, ported to oxitest.

Every test reads ``localwebserver`` from ``__fixtures__.py``: one Flask server,
started by the first test that reads it and stopped after the last test.
"""

from activesoup import driver
from oxitest import Fixtures

# `fx.activesoup.localwebserver`, not a `localwebserver: Fixture[LocalWebServer]`
# parameter: ty and pyright both reject `Fixture[T]` (see NOTES.md).


def test_form_submission_includes_form_fields_which_arent_specified(fx: Fixtures) -> None:
    localwebserver = fx.activesoup.localwebserver
    d = driver.Driver()
    page = d.get(f"http://localhost:{localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"})

    assert result._raw_response.json() == {
        "visible_field": "my-value",
        "visible-field-with-value": "preset-value",
        "some-hidden-field": "5",
    }, "a submit sends the form's unspecified fields with their preset values"


def test_unspecified_fields_can_be_suppressed_on_form_submission(fx: Fixtures) -> None:
    localwebserver = fx.activesoup.localwebserver
    d = driver.Driver()
    page = d.get(f"http://localhost:{localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"}, suppress_unspecified=True)

    assert result._raw_response.json() == {"visible_field": "my-value"}, (
        "suppress_unspecified=True sends only the given fields"
    )


def test_can_submit_form_without_explicit_method(fx: Fixtures) -> None:
    localwebserver = fx.activesoup.localwebserver
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/html/page_with_form_no_method.html"
    )

    result = page.find('.//form[@id="no-method"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}, (
        "a form with no method attribute still submits its field"
    )


def test_can_submit_form_without_explicit_action(fx: Fixtures) -> None:
    localwebserver = fx.activesoup.localwebserver
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/form/page_with_form_no_method.html"
    )
    result = page.find('.//form[@id="no-action"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}, (
        "a form with no action attribute submits to the page's own URL"
    )


def test_submits_checked_checkboxes_and_selected_radios(fx: Fixtures) -> None:
    localwebserver = fx.activesoup.localwebserver
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/form/page_with_checkboxes_and_radios.html"
    )

    result = page.find(".//form").submit(data={})

    assert result._raw_response.json() == {
        "checkbox-field-1": ["label-1", "label-2", "label-3"],
        "radio-field-1": "label-1",
    }, "a submit sends every checked checkbox and the selected radio"
