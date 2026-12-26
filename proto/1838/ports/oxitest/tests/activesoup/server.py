"""The Flask stub server behind the activesoup form tests.

Ported from activesoup's tests/conftest.py (MIT). A plain module, not a
declaration file, so ``__fixtures__.py`` and ``test_forms.py`` import one
``LocalWebServer`` class instead of two copies of it.
"""

import atexit
import multiprocessing
from os import path
from typing import Any, Dict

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

        self._local_web_server.run(host=host, port=port)

    def _await_remote_server_up(self, timeout):
        import time

        import requests

        for _ in range(timeout):
            # oxitest has no pytest.fail(), so this raises RuntimeError. pytest's
            # Failed is a BaseException that escapes the `except Exception` below;
            # a RuntimeError would not, so the check sits outside the try.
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
