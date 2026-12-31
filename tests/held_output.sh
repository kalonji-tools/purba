# shellcheck shell=bash
# The screen of a run whose text below `wrote:` holds what CPython or Rust wrote.

# Copies the screen on stdin, and leaves out what differs there from one machine or one
# CPython to the next: the frames of a traceback, the source line under a warning, each
# blank line, the folder of a file, the place and the pid of a panic, and what CPython says
# of the call whose exception it ignored.
steady() {
  sed -E \
    -e '/^      Traceback \(most recent call last\):$/d' \
    -e '/^        /d' \
    -e '/^ *$/d' \
    -e 's#^      /.*/([a-z_]+\.py:[0-9]+: [A-Za-z]+Warning: )#      \1#' \
    -e "s/^(      thread )'.*( panicked at [^:]*):.*/\1…\2/" \
    -e 's/^(      Exception ignored) .*/\1 …/'
}

# Whether `output`, as `steady` copies it, is the text on stdin.
screen_is() {
  local screen
  screen=$(steady <<<"${output:?set by run}")
  diff -u - <(printf '%s\n' "${screen}")
}
