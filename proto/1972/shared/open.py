"""PROTOTYPE (#1972): open.py OUT: a project for each thing that the record leaves open, for run.sh."""
import importlib.util, sys, tempfile
from pathlib import Path

sys.argv, out = [sys.argv[0], tempfile.mkdtemp()], Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("lines", Path(__file__).resolve().parent / "lines.py")
lines = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lines)
HEAD, small, takes, test = lines.HEAD, lines.small, lines.takes, lines.test
ROWS = 'return os.environ["PROJECT"] + ".rows"'
ADD = "    with open(value, 'a') as file:\n        file.write('x')\n    one = str(value)\n    assert one != ''\n"
ROW = '''

class Row(Checkpoints[str, int], Fingerprints[str]):
    def __init__(self, url: str = use(Web)) -> None:
        self.url = url

    def open(self) -> str:
        return self.url

    def checkpoint(self, value: str, /) -> int:
        return int(get(value + "/get"))

    def restore(self, value: str, mark: int, /) -> None:
        RESTORE

    def fingerprint(self, value: str, /) -> object:
        return get(value + "/get")
'''
ONE = {
    "a-value-of-a-class-of-the-module": "import dataclasses\n" + HEAD + "\n\n@dataclasses.dataclass(frozen=True)\nclass Address:\n    port: int\n\n\nclass Db(Shared[Address], Fingerprints[Address]):\n    def start(self) -> Address:\n        return Address(7)\n\n    def stop(self, value: Address, /) -> None:\n        pass\n\n    def fingerprint(self, value: Address, /) -> object:\n        return value\n\n\ndef test_a(value: Address = use(Db)) -> None:\n    one = (isinstance(value, Address), value.port)\n    assert one == (True, 7)\n",
    "a-breakpoint-in-start": HEAD + small("Db", "breakpoint(); return 1") + takes("test_a", "Db"),
    "start-changes-the-environment": HEAD + small("Db", "os.environ['DB'] = 'up'; return 1") + "\n\ndef test_a(value: object = use(Db)) -> None:\n    one = (str(value), os.environ.get('DB'))\n    assert one == ('1', None)\n",
    "an-earlier-case-ends-the-server-late": HEAD + test("test_kills_late", "/die?300") + test("test_slow", body="    time.sleep(0.6)\n").replace("said = get(url + \"/get\")\n    assert said != \"\"", "one = len(url)\n    assert one != 0") + test("test_b"),
    "a-new-start-fails": HEAD + small("Db", ROWS.replace("return ", "path = ") + "\n        if os.path.exists(path):\n            raise OSError('the folder is not empty')\n        return path", print_="return open(value).read() if os.path.exists(value) else ''") + takes("test_quiet", "Db") + takes("test_adds", "Db", ADD) + takes("test_b", "Db"),
    "a-rerun-cannot-judge": HEAD + small("Db", ROWS, print_="return open(value).read() if os.path.exists(value) else ''") + takes("test_quiet", "Db") + takes("test_adds", "Db", ADD) + takes("test_b", "Db"),
    "a-fingerprint-that-never-repeats": HEAD + small("Db", print_="return time.monotonic_ns() > 0 and os.urandom(2).hex()") + takes("test_a", "Db") + takes("test_b", "Db") + takes("test_c", "Db"),
    "a-restore-that-raises": HEAD + ROW.replace("RESTORE", "raise OSError('no undo')") + test("test_adds", "/inc", stock="Row") + test("test_b", stock="Row") + test("test_c"),
    "a-restore-that-works": HEAD + ROW.replace("RESTORE", 'while int(get(value + "/get")) > mark:\n            get(value + "/dec")') + test("test_adds", "/inc", stock="Row") + test("test_b", stock="Row") + test("test_c"),
    "only-a-replay-changes-it": HEAD + "\n\ndef test_a(url: str = use(Web)) -> None:\n    marker = os.environ['PROJECT'] + '.ran'\n    if os.path.exists(marker):\n        get(url + '/inc')\n    open(marker, 'w').close()\n    beat = threading.Thread(target=time.sleep, args=(0.3,))\n    beat.start()\n    said = get(url + '/get')\n    assert said != ''\n    assert len(said) == 1\n" + test("test_b"),
    "the-test-fails-too": HEAD + "\n\ndef test_a(url: str = use(Web)) -> None:\n    said = get(url + '/inc')\n    assert said == '5'\n" + test("test_b"),
    "the-stock-writes-a-line": HEAD + small("Db", "print('db: started', flush=True); return 1", "print('db: stopped', flush=True)") + takes("test_a", "Db") + "\n\ndef test_b(value: object = use(Db)) -> None:\n    one = str(value)\n    assert one == '2'\n",
    "the-server-writes-as-a-case-fails": HEAD + "\n\ndef test_a(url: str = use(Web)) -> None:\n    said = get(url + '/get')\n    assert said == '5'\n",
    "two-shared-stocks-one-changed": HEAD + "\n\nclass Other(Web):\n    pass\n\n\ndef test_a(one: str = use(Web), two: str = use(Other)) -> None:\n    get(two + '/inc')\n    said = get(one + '/get')\n    assert said == '0'\n\n\ndef test_b(one: str = use(Web), two: str = use(Other)) -> None:\n    get(two + '/inc')\n    said = get(one + '/get')\n    assert said == '0'\n",
    "a-suppressed-change": HEAD + "\n\n# purba: suppress[stock-left-changed] a try" + test("test_adds", "/inc").lstrip("\n").join(["\n", ""]) + test("test_b"),
    "a-case-that-hangs-runs-again-past-its-limit": HEAD + test("test_a") + test("test_hangs", body='    get(url + "/inc")\n    time.sleep(60)\n') + test("test_b"),
    "one-change-in-two-shared-stocks": HEAD + small("Shop", "return self.url", print_="return get(value + '/get')", init="    def __init__(self, url: str = use(Web)) -> None:\n        self.url = url\n\n") + "".join(f"\n\ndef {name}(url: object = use(Shop)) -> None:\n    said = get(str(url) + '{path}')\n    assert said != ''\n" for name, path in (("test_quiet", "/get"), ("test_adds", "/inc"), ("test_b", "/get"))),
    "a-replay-leaves-a-file-and-changes-it": HEAD + "\n\ndef test_a(url: str = use(Web)) -> None:\n    beat = threading.Thread(target=time.sleep, args=(0.3,))\n    beat.start()\n    said = get(url + '/get')\n    assert said == '0'\n    assert len(said + get(url + '/inc') + str(open('left.txt', 'w').close())) == 6\n" + test("test_b"),
    "no-selected-case-takes-it": HEAD + "\n\ndef test_a() -> None:\n    one = len([0])\n    assert one == 1\n",
}
for name, text in ONE.items():
    (out / name / "tests").mkdir(parents=True)
    (out / name / "pyproject.toml").write_text("[tool.purba]\n" + ('timeout = "1 s"\n' if "past-its-limit" in name else ""))
    (out / name / "tests/test_web.py").write_text(text)
