"""A port of activesoup's tests/test_forms.py (MIT), with the fixture `localwebserver` it takes
from activesoup's tests/conftest.py."""

import atexit
import multiprocessing
import warnings
from os import path
from typing import Any, Dict

from purba import Fingerprints, Samples, use

# requests and urllib3 add warning filters as they load; a test keeps the run's filters.
with warnings.catch_warnings():
    from activesoup import driver

_local_directory = path.dirname(path.abspath(__file__))
_test_files_directory = path.join(_local_directory, "test_files")


def render(req_path):
    path_to_file = path.realpath(path.join(_test_files_directory, req_path))
    if not path_to_file.startswith(_test_files_directory):
        raise RuntimeError("Path outside of _test_files_directory")

    with open(path_to_file, "r") as f:
        return f.read()


def _render_multidict(multidict) -> Dict[str, Any]:
    data = dict(multidict)
    for fname, fvalues in multidict.lists():
        if len(fvalues) > 1:
            data[fname] = fvalues

    return data


class LocalWebServer:
    def __enter__(self):
        return self

    def __exit__(self, *args, **kwargs):
        self.stop()

    def __init__(self, port):
        self.port = port

    def _start_local(self, parent_pipe, host, port):
        import json

        import flask

        self._parent_pipe = parent_pipe
        self._local_web_server = flask.Flask(__name__)

        @self._local_web_server.route("/html/<name>")
        def page(name):
            return render(name)

        @self._local_web_server.route("/form/<name>", methods=["GET", "POST"])
        def form(name):
            req = flask.request
            if req.method == "POST":
                data = _render_multidict(req.form)
                return (json.dumps(data), 200, {"Content-Type": "application/json"})
            else:
                return render(name)

        @self._local_web_server.route("/status")
        def status():
            return ""

        @self._local_web_server.route("/json")
        def json_request():
            req = flask.request
            return (
                json.dumps(_render_multidict(req.args)),
                200,
                {"Content-Type": "application/json"},
            )

        @self._local_web_server.route("/csv")
        def csv_document():
            return ("Col1,Col2\nVal1,Val2", 200, {"Content-Type": "text/csv"})

        self._local_web_server.run(host=host, port=port)

    def _await_remote_server_up(self, timeout):
        import time

        import requests

        for _ in range(timeout):
            # pytest.fail escaped the `except Exception` below; a RuntimeError must sit outside it
            if not self._serverthread.is_alive():
                raise RuntimeError("Stub HTTP Server terminated unexpectedly")
            try:
                if requests.get(
                    "http://localhost:{port}/status".format(port=self.port)
                ).status_code in range(200, 300):
                    return
            except Exception as e:
                print(e)
                pass
            time.sleep(1)

        raise RuntimeError(
            "Timed out waiting {timeout} seconds for local web server to start".format(
                timeout=timeout
            )
        )

    def start_remote(self, timeout=10):
        self._remote_pipe = multiprocessing.Pipe()

        self._serverthread = multiprocessing.Process(
            target=self._start_local,
            kwargs={
                "parent_pipe": self._remote_pipe,
                "host": "127.0.0.1",
                "port": self.port,
            },
        )

        self._serverthread.start()
        atexit.register(self.stop)
        self._await_remote_server_up(timeout)

    def stop(self):
        self._serverthread.terminate()
        self._serverthread.join()


class localwebserver(Samples[LocalWebServer], Fingerprints[LocalWebServer]):
    """The conftest's session fixture, as a stock: a server for each case, stopped after it."""

    def sample(self) -> LocalWebServer:
        lws = LocalWebServer(port=60123)
        lws.start_remote()
        return lws

    def discard(self, value: LocalWebServer, /) -> None:
        value.stop()

    def fingerprint(self, value: LocalWebServer, /) -> object:
        return value._serverthread.is_alive()  # the server keeps no state a request changes


def test_form_submission_includes_form_fields_which_arent_specified(
    localwebserver: LocalWebServer = use(localwebserver),
) -> None:
    d = driver.Driver()
    page = d.get(f"http://localhost:{localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"})

    assert result._raw_response.json() == {
        "visible_field": "my-value",
        "visible-field-with-value": "preset-value",
        "some-hidden-field": "5",
    }


def test_unspecified_fields_can_be_suppressed_on_form_submission(
    localwebserver: LocalWebServer = use(localwebserver),
) -> None:
    d = driver.Driver()
    page = d.get(f"http://localhost:{localwebserver.port}/html/page_with_form.html")
    result = page.form.submit({"visible_field": "my-value"}, suppress_unspecified=True)

    assert result._raw_response.json() == {"visible_field": "my-value"}


def test_can_submit_form_without_explicit_method(
    localwebserver: LocalWebServer = use(localwebserver),
) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/html/page_with_form_no_method.html"
    )

    result = page.find('.//form[@id="no-method"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}


def test_can_submit_form_without_explicit_action(
    localwebserver: LocalWebServer = use(localwebserver),
) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/form/page_with_form_no_method.html"
    )
    result = page.find('.//form[@id="no-action"]').submit(
        {"fieldname": "value"}, suppress_unspecified=True
    )

    assert result._raw_response.json() == {"fieldname": "value"}


def test_submits_checked_checkboxes_and_selected_radios(
    localwebserver: LocalWebServer = use(localwebserver),
) -> None:
    d = driver.Driver()
    page = d.get(
        f"http://localhost:{localwebserver.port}/form/page_with_checkboxes_and_radios.html"
    )

    result = page.find(".//form").submit(data={})

    assert result._raw_response.json() == {
        "checkbox-field-1": ["label-1", "label-2", "label-3"],
        "radio-field-1": "label-1",
    }
