"""Counts each call of sys.unraisablehook per case. `forced`: only a collection that this plugin forces after the case shows it."""
import gc, json, os, sys, warnings
import pytest

HITS, SEEN, BAD, NOW = [], [], {}, {"case": None, "forced": False}


def hook(args):
    value = args.exc_value
    HITS.append({**NOW, "message": args.err_msg, "type": args.exc_type.__name__, "text": str(value)[:150], "object": repr(args.object)[:120]})


@pytest.hookimpl(trylast=True)
def pytest_collection_finish():
    gc.collect()
    gc.freeze()
    sys.unraisablehook = hook


@pytest.hookimpl(wrapper=True, tryfirst=True)
def pytest_runtest_protocol(item):
    NOW.update(case=item.nodeid, forced=False)
    sys.unraisablehook = hook
    result = yield
    NOW["forced"] = True
    gc.collect()
    NOW.update(case=None, forced=False)
    return result


def pytest_runtest_logreport(report):
    if report.when == "setup":
        SEEN.append(report.nodeid)
    if report.outcome != "passed":
        BAD[report.nodeid] = report.outcome


def pytest_sessionfinish(session):
    if "PYTEST_XDIST_WORKER" not in os.environ and session.config.pluginmanager.hasplugin("dsession") and getattr(session.config.option, "numprocesses", None):
        return
    worker = os.environ.get("PYTEST_XDIST_WORKER", "one")
    with open(f"{os.environ['IGNORED_OUT']}.{worker}.json", "w") as f:
        json.dump({"cases": len(SEEN), "passed": len(set(SEEN) - set(BAD)), "bad": BAD, "hits": HITS}, f)
