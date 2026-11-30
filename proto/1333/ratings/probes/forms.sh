#!/usr/bin/env bash
# Probe the wheel of 6117b92a: each line of the registered tags.
set -uo pipefail
V="$1" # the venv
P="$(mktemp -d)"
cd "$P" || exit 1
mkdir tests
cat >tests/test_net.py <<'EOF'
import purba


@purba.tag("network")
def test_fetch():
    assert 1 + 1 == 2


@purba.tag("slow")
def test_crunch():
    assert sum(range(4)) == 6


def test_plain():
    assert "a" * 2 == "aa"
EOF
run() {
  echo "\$ $*"
  "$@"
  echo "exit $?"
  echo
}
printf '[tool.purba.tags]\nslow = "takes over a second"\nnetwork = "needs the network"\n' >pyproject.toml
echo "## registered"
run "$V/bin/purba" tests
run "$V/bin/purba" 'tag(slow)'
run "$V/bin/purba" 'tag(slw)'
sed -i 's/tag("network")/tag("netwrk")/' tests/test_net.py
echo "## misspelled on the test, wording a then b"
run "$V/bin/purba" tests
run env PURBA_WORDS=2 "$V/bin/purba" tests
sed -i 's/tag("netwrk")/tag("network")/' tests/test_net.py
printf '[tool.purba.tags]\nslow = "takes over a second"\nnetwork = "needs the network"\nflaky = ""\n' >pyproject.toml
echo "## a tag with no meaning"
run "$V/bin/purba" tests
printf '[tool.purba]\ntags = ["slow", "network"]\n' >pyproject.toml
echo "## a list, as pytest writes it"
run "$V/bin/purba" tests
printf '[tool.purba]\n' >pyproject.toml
echo "## no table"
run "$V/bin/purba" tests
cd / && rm -rf "$P"
