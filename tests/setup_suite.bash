# Each run of purba draws a new seed, and a run that fails prints it. So the
# tests run under one seed.
# https://bats-core.readthedocs.io/en/stable/writing-tests.html
#
# The tests read no setting of the person who runs them: the user's file and the dials of the
# environment change what purba prints, RUST_BACKTRACE changes the text of a panic, and the
# two others colour a traceback. No test can move the system's file.
# https://docs.python.org/3.14/using/cmdline.html#controlling-color
setup_suite() {
  export PURBA_RANDOM_SEED=81
  export XDG_CONFIG_HOME="${BATS_SUITE_TMPDIR:?set by bats}/config"
  unset PURBA_CASES_AT_ONCE PURBA_PASSED_OUTPUT RUST_BACKTRACE FORCE_COLOR PYTHON_COLORS
  if [[ -e /etc/purba/purba.toml ]]; then
    echo "/etc/purba/purba.toml can change what purba prints: move it away for this suite" >&2
    return 1
  fi
}
