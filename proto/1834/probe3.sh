#!/usr/bin/env bash
# Probe 3 for purba #1784: K, G2 and M of probe2, with literal expected values.
set -u
source <(sed -n '/^head()/,/^setup()/p' /tmp/claude-1784-68dc11/probe/probe2.sh)
V=${V:-/tmp/claude-1784-68dc11/venv}; PURBA=$V/bin/purba; ROOT=/tmp/claude-1784-68dc11/probe/runs2

echo "=================== K: a run reads the server of the run before it"
rm -rf "$ROOT/stale"; setup stale
{ head 18202 one; echo 'def test_body():'; echo '    assert get() == "one"'; } >"$ROOT/stale/test_stale.py"
echo "-- run 1, the server answers one:"; run stale test_stale.py; alive stale
sed -i 's/PORT, BODY = 18202, "one"/PORT, BODY = 18202, "two"/; s/assert get() == "one"/assert get() == "two"/' "$ROOT/stale/test_stale.py"
grep -n '"two"' "$ROOT/stale/test_stale.py"
echo "-- run 2, the code now answers two:"; run stale test_stale.py; alive stale; reap stale

echo "=================== G2: a test that ends the load's server with os.kill"
rm -rf "$ROOT/kill"; setup kill
{ head 18203 one; cat <<'EOF'
def test_a_kills_it():
    os.kill(P.pid, signal.SIGTERM)
    time.sleep(0.2)
    assert not up()
def test_b_gets():
    assert get() == "one"
EOF
} >"$ROOT/kill/test_kill.py"
run kill test_kill.py; alive kill; reap kill

echo "=================== M: a later module binds the port of a load's server"
rm -rf "$ROOT/later"; setup later
{ head 18205 one; echo 'def test_first_module():'; echo '    assert get() == "one"'; } >"$ROOT/later/test_a_first.py"
cat >"$ROOT/later/test_b_later.py" <<'EOF'
import socket
def test_binds_its_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 18205))
    s.close()
EOF
run later; alive later; reap later
