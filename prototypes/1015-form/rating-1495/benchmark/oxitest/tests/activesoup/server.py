"""The local web server that activesoup's form tests submit to.

Ported from activesoup's tests/conftest.py (MIT, jelford/activesoup@3ae6c830).
It is a plain module, not ``__fixtures__.py``, because the server process is
started with "spawn" and must import this class by name (see NOTES.md).
"""

import atexit
import json
import multiprocessing
import time
from os import path

import flask
import requests
from werkzeug.datastructures import MultiDict

_local_directory = path.dirname(path.abspath(__file__))
_test_files_directory = path.join(_local_directory, "test_files")


def render(req_path: str) -> str:
    path_to_file = path.realpath(path.join(_test_files_directory, req_path))
    if not path_to_file.startswith(_test_files_directory):
        raise RuntimeError("Path outside of _test_files_directory")

    with open(path_to_file) as f:
        return f.read()


def _render_multidict(multidict: MultiDict[str, str]) -> dict[str, str | list[str]]:
    data: dict[str, str | list[str]] = dict(multidict)
    for fname, fvalues in multidict.lists():
        if len(fvalues) > 1:
            data[fname] = fvalues

    return data


class LocalWebServer:
    def __init__(self, port: int) -> None:
        self.port = port

    def _start_local(self, host: str, port: int) -> None:
        app = flask.Flask(__name__)

        @app.route("/html/<name>")
        def page(name: str) -> str:
            return render(name)

        @app.route("/form/<name>", methods=["GET", "POST"])
        def form(name: str) -> str | tuple[str, int, dict[str, str]]:
            req = flask.request
            if req.method == "POST":
                data = _render_multidict(req.form)
                return (json.dumps(data), 200, {"Content-Type": "application/json"})
            return render(name)

        @app.route("/status")
        def status() -> str:
            return ""

        app.run(host=host, port=port)

    def _await_remote_server_up(self, timeout: int) -> None:
        for _ in range(timeout):
            # Outside the `try`: pytest.fail raised a BaseException that
            # `except Exception` let through; a RuntimeError would be swallowed.
            if not self._serverthread.is_alive():
                raise RuntimeError("Stub HTTP Server terminated unexpectedly")
            try:
                status = requests.get(f"http://localhost:{self.port}/status").status_code
                if status in range(200, 300):
                    return
            except Exception as e:
                print(e)
            time.sleep(1)

        raise RuntimeError(f"Timed out waiting {timeout} seconds for local web server to start")

    def start_remote(self, timeout: int = 10) -> None:
        # "spawn", not the Linux default "fork": oxitest's process has threads
        # of its own, and Python warns that fork() then may deadlock the child.
        self._serverthread = multiprocessing.get_context("spawn").Process(
            target=self._start_local,
            kwargs={"host": "127.0.0.1", "port": self.port},
        )
        self._serverthread.start()
        atexit.register(self.stop)
        self._await_remote_server_up(timeout)

    def stop(self) -> None:
        self._serverthread.terminate()
        self._serverthread.join()
