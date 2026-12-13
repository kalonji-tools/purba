"""activesoup's tests/test_forms.py, ported to oxitest.

Ported from activesoup (MIT, jelford/activesoup@3ae6c830). Every test reads
``localwebserver`` from ``__fixtures__.py`` beside it through ``fx``, not
``Fixture[LocalWebServer]``: neither ty nor pyright reads ``Fixture[T]`` as
``T`` (see NOTES.md).
"""

from activesoup import driver
from oxitest import Fixtures


def test_form_submission_includes_form_fields_which_arent_specified(fx: Fixtures) -> None:
    d = driver.Driver()
    page = d.get(f"http://localhost:{fx.activesoup.localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"})

    assert result._raw_response.json() == {
        "visible_field": "my-value",
        "visible-field-with-value": "preset-value",
        "some-hidden-field": "5",
    }, "a submission should carry the form's preset and hidden fields too"


def test_unspecified_fields_can_be_suppressed_on_form_submission(fx: Fixtures) -> None:
    d = driver.Driver()
    page = d.get(f"http://localhost:{fx.activesoup.localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"}, suppress_unspecified=True)

    assert result._raw_response.json() == {"visible_field": "my-value"}, (
        "suppress_unspecified should send only the given fields"
    )


def test_can_submit_form_without_explicit_method(fx: Fixtures) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{fx.activesoup.localwebserver.port}/html/page_with_form_no_method.html"
    )

    result = page.find('.//form[@id="no-method"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}, (
        "a form with no method should still submit its fields"
    )


def test_can_submit_form_without_explicit_action(fx: Fixtures) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{fx.activesoup.localwebserver.port}/form/page_with_form_no_method.html"
    )
    result = page.find('.//form[@id="no-action"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}, (
        "a form with no action should submit to the page's own URL"
    )


def test_submits_checked_checkboxes_and_selected_radios(fx: Fixtures) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{fx.activesoup.localwebserver.port}/form/page_with_checkboxes_and_radios.html"
    )

    result = page.find(".//form").submit(data={})

    assert result._raw_response.json() == {
        "checkbox-field-1": ["label-1", "label-2", "label-3"],
        "radio-field-1": "label-1",
    }, "only checked checkboxes and the selected radio should be submitted"
