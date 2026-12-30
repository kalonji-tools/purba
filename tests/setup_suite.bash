# Each run of purba draws a new seed, and a run that fails prints it. So the
# tests run under one seed.
# https://bats-core.readthedocs.io/en/stable/writing-tests.html
setup_suite() {
  export PURBA_RANDOM_SEED=81
}
