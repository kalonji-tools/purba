#   the decisions, in docs/decisions: execution refuses a fixture whose function
#   yields; execution refuses an async fixture in a sync test; a test names the
#   fixture of each input; purba checks a stock's undo. Some names are too long
#   for a line.
#
# What execution refuses of a fixture and of a `use(…)`, in the modules of
# tests/use_refused. Each test runs a copy of that folder, since a stock writes
# the log of its calls to `../log.txt`. Each case matches the exit code and the
# whole stdout and stderr. `boom` raises once fixtures calls it, so a line
# without it shows that the refusal came before any fixture ran.
#
# bash 3.2 on macOS fails a test at a `[[ ]]` only on its last line, so `run -N`
# checks each exit code, and `|| false` ends each other check.
# https://bats-core.readthedocs.io/en/stable/gotchas.html#or-did-not-fail-my-test

: "${BATS_TEST_DIRNAME:?set by bats}"
bats_require_minimum_version 1.5.0

setup() {
  cp -R "${BATS_TEST_DIRNAME}/use_refused" "${BATS_TEST_TMPDIR:?set by bats}/run"
  cd "${BATS_TEST_TMPDIR}/run" || return
}

# Checks what purba printed of test_stock_coroutine.py, where each stock but Kept gives a
# coroutine or an async generator. In the way out <way>, @ is the method and % the test.
#
#   gave <way>
gave() {
  local way=$1 module=test_stock_coroutine.py
  # The line of <method> of <stock> at <line> in the test <test>.
  line() {
    local words="$1.$2 at kept.py:$3 gave a coroutine${5:-}${way//@/$2}"
    printf '%s' "${words//%/$4}"
  }
  local sample stream discard restore print open first mark
  sample=$(line Lazy sample 46 test_sample)
  stream='Streamy.sample at kept.py:70 gave an async generator: make sample return the value'
  discard=$(line Leaky discard 61 test_discard)
  restore=$(line Stuck restore 88 test_restore)
  print=$(line Twice fingerprint 110 test_fingerprint ' after restore')
  open=$(line Opened open 130 test_open)
  # The first fingerprint, as the stock opens, says no "after restore".
  first=$(line Printed fingerprint 154 test_first)
  mark=$(line Marked checkpoint 163 test_checkpoint)
  # A fingerprint that gives a coroutine leaves its stock unchecked, as one that raises.
  local later="${module}::test_fingerprint left Twice unchecked"
  diff -u - <(printf '%s\n' "${output}") <<LINES || return 1
${module}::test_sample project error: ${sample}
${module}::test_stream project error: ${stream}
${module}::test_discard passed
${module}::test_discard project error: ${discard}
${module}::test_restore passed
${module}::test_restore project error: ${restore}
${module}::test_fingerprint passed
${module}::test_fingerprint project error: ${print}
${module}::test_later blocked: ${later}
${module}::test_open project error: ${open}
${module}::test_first project error: ${first}
${module}::test_checkpoint project error: ${mark}
9 cases: 3 passed, 6 blocked; 8 project errors
rerun 6 blocked, 3 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # Kept undoes before Lazy refuses its case, and after Leaky gives a coroutine.
  diff -u - ../log.txt <<'LINES' || return 1
Kept.sample
Kept.discard
Kept.sample
Kept.discard
LINES
  [[ -z "${stderr}" ]]
}

@test "a fixture that yields is refused before any fixture runs, and its line names the way to it" {
  run -4 --separate-stderr purba test_yield.py

  local out=', and purba runs nothing after a yield: return the value, or make @ a class of'
  out+=' Samples and Fingerprints, with the rest in discard'
  local db="yields at test_yield.py:16${out//@/temp_db}"
  local never="never, the fixture of n, yields at test_yield.py:31${out//@/never}"
  # The first yield of counted's own code, below the yield of a nested function.
  local counted="counted, the fixture of n, yields at kept.py:28${out//@/counted}"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_yield.py::test_insert project error: temp_db, the fixture of db, ${db}
test_yield.py::test_deep project error: temp_db, the fixture of db through app, ${db}
test_yield.py::test_deeper project error: temp_db, the fixture of db through pool → app, ${db}
test_yield.py::test_never project error: ${never}
test_yield.py::test_both project error: temp_db, the fixture of db, ${db}; ${never/ of n,/ of m,}
test_yield.py::test_counted project error: ${counted}
test_yield.py::test_opened passed
test_yield.py::test_numbers passed
8 cases: 2 passed, 6 blocked; 6 project errors
rerun 6 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

# Makes each test of the module <module> async.
make_async() {
  sed 's/^def test_/async def test_/' "$1" >../async.py && mv ../async.py "$1"
}

@test "a sync test gets no async fixture, and no test a coroutine that its fixture gives" {
  run -4 --separate-stderr purba test_async.py

  # Each line names the line of the fixture's def, and a partial, which has no
  # def, names none.
  local query='pool at test_async.py:12, the fixture of db, is async, and test_query is not:'
  query+=' make test_query async'
  local rows='rows, the fixture of r, yields at test_async.py:17, and purba runs nothing after a'
  rows+=' yield: return the value, or make rows a class of Samples and Fingerprints, with the rest'
  rows+=' in discard'
  local gave='gave a coroutine: make lazy async, and await the coroutine'
  local lazy="lazy at test_async.py:20, the fixture of db, ${gave}"
  local stream='stream at test_async.py:24, the fixture of r, gave an async generator:'
  stream+=' make stream return the value'
  local sized='sized_pool, the fixture of db, is async, and test_sized is not:'
  sized+=' make test_sized async'
  local sized_lazy="sized_lazy, the fixture of db, ${gave/lazy/sized_lazy}"
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_async.py::test_query project error: ${query}
test_async.py::test_rows project error: ${rows}
test_async.py::test_lazy project error: ${lazy}
test_async.py::test_stream project error: ${stream}
test_async.py::test_sized project error: ${sized}
test_async.py::test_sized_lazy project error: ${sized_lazy}
6 cases: 6 blocked; 6 project errors
rerun 6 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  # The stock built before lazy undoes, and boom, after lazy, never runs.
  diff -u - ../log.txt <<'LINES' || false
Kept.sample
Kept.discard
LINES
  # Python prints no RuntimeWarning for a coroutine that nobody awaited.
  [[ -z "${stderr}" ]] || false

  # An async test can take pool, so boom, which test_query names before pool, raises.
  make_async test_async.py
  run -4 --separate-stderr purba test_async.py
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_async.py::test_query project error: boom raised ConnectionError: a fixture ran
    raised in boom() at test_async.py:9
test_async.py::test_rows project error: ${rows}
test_async.py::test_lazy project error: ${lazy}
test_async.py::test_stream project error: ${stream}
test_async.py::test_sized passed
test_async.py::test_sized_lazy project error: ${sized_lazy}
6 cases: 1 passed, 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a method of a stock that gives a coroutine refuses its case, or is an error beside it" {
  run -4 --separate-stderr purba test_stock_coroutine.py

  gave ', and % is not async: make % async'
}

@test "a sync method that gives a coroutine is refused in an async test too" {
  make_async test_stock_coroutine.py

  run -4 --separate-stderr purba test_stock_coroutine.py

  gave ': make @ async, and await the coroutine'
}

@test "an async fixture or method that gives a coroutine is told to await it" {
  run -4 --separate-stderr purba test_gives_later.py

  local at='at test_gives_later.py' gave='gave a coroutine: await the coroutine in'
  local pours="Pours.discard ${at}:36 gave an async generator: make discard do its work"
  pours+=' with no async generator'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_gives_later.py::test_fixture project error: lazy ${at}:8, the fixture of n, ${gave} lazy
test_gives_later.py::test_sample project error: Lazy.sample ${at}:17 ${gave} sample
test_gives_later.py::test_discard passed
test_gives_later.py::test_discard project error: Leaky.discard ${at}:31 ${gave} discard
test_gives_later.py::test_discard_iterates passed
test_gives_later.py::test_discard_iterates project error: ${pours}
4 cases: 2 passed, 2 blocked; 4 project errors
rerun 2 blocked, 2 project errors: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a value by position in a use(…) is refused under value-by-position, before any fixture" {
  run -4 --separate-stderr purba test_by_place.py

  local one='[value-by-position] use(stocked, …) gives 1 value by position; name it: books=…'
  local two='[value-by-position] use(pair, …) gives 2 values by position; name each: a=…, b=…'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_by_place.py::test_default project error: ${one} (line 21)
test_by_place.py::test_two project error: ${two} (line 26)
test_by_place.py::test_more project error: ${two/2 values/3 values} (line 31)
test_by_place.py::test_other project error: ${one} (shelves.py:8)
test_by_place.py::test_member::emma project error: ${one} (line 46)
5 cases: 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "under a suppression of value-by-position, a fixture takes each value at its place" {
  run -1 --separate-stderr purba test_by_place_suppressed.py

  local one='⚠ suppressed [value-by-position] use(stocked, …) gives 1 value by position;'
  one+=' name it: books=…'
  local key='⚠ suppressed [value-by-position] use(pair, …) gives 1 value by position;'
  key+=' name it: a=… (line 29)'
  local first='⚠ suppressed [value-by-position] use(first, …) gives 1 value by position;'
  first+=' name it: a=… (line 44)'
  local each='      reason: each case gives its book by place'
  # The replay reads the second expectation, so it reads the value by position too.
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_by_place_suppressed.py::test_default passed
    ${one} (line 23)
      reason: stocked takes its books by place
test_by_place_suppressed.py::test_key_wins passed
    ${key}
      reason: a key keeps its value
test_by_place_suppressed.py::test_replayed failed
    assert got == ["Dune"]
      expected  ['Dune']
      reading   ['Emma']
    ${one} (line 36)
      reason: a replay builds the value again
test_by_place_suppressed.py::test_first passed
    ${first}
      reason: a positional-only parameter has no key
test_by_place_suppressed.py::test_member::emma passed
    ${one} (line 55)
${each}
test_by_place_suppressed.py::test_member::ulysses passed
    ${one} (line 56)
${each}
test_by_place_suppressed.py::test_member::dune passed
7 cases: 6 passed, 1 failed; 6 suppressed
rerun 1 failed: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppression of value-by-position shows the warning of each part that sees a breach" {
  run -4 --separate-stderr purba test_by_place_both.py

  local by='⚠ suppressed [value-by-position]'
  local moby="${by} moby passes 2 inputs by position: name each: member=…, seen=…"
  local use="${by} use(stocked, …) gives 1 value by position; name it: books=…"
  local typo='use(cat, …) gives membr, which is no parameter of cat (line 33): cat takes library'
  # CPython 3.12 to 3.14 give this message alike; 3.14 rewords that of list.index.
  local raised="ValueError: invalid literal for int() with base 10: 'Emma'"
  # A case that raises, or that another fault refuses, leaves execution's part
  # unjudged, so no line calls the suppression unused.
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_by_place_both.py::test_member::moby passed
    ${moby}
      reason: the case and its use(…) both give by place
    ${use} (line 18)
      reason: the case and its use(…) both give by place
test_by_place_both.py::test_raises raised: ${raised}
    ${use} (line 22)
      reason: the act raises after the build
test_by_place_both.py::test_blocked::typo project error: ${typo}
3 cases: 1 passed, 1 raised, 1 blocked; 1 project error; 3 suppressed
rerun 1 raised, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a suppression of value-by-position that no use(…) and no case(…) breaks is an error" {
  run -4 --separate-stderr purba test_by_place_unused.py

  local unused='line 8 suppresses value-by-position, which test_keyed does not break'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_by_place_unused.py::test_keyed passed
test_by_place_unused.py project error: ${unused}
1 case: 1 passed; 1 project error
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a key that the fixture does not take is refused before any fixture runs" {
  run -4 --separate-stderr purba test_key.py

  # A key near a parameter names it, and a key near none names each parameter.
  local typo='use(cat, …) gives membr, which is no parameter of cat (line 24): cat takes library'
  local star='use(spread, …) gives items, which is no parameter of spread (line 34):'
  star+=' spread takes no parameter'
  local book='use(stocked, …) gives book, which is no parameter of stocked (line 44):'
  book+=' did you mean books?'
  local wide='use(grid, …) gives width, which is no parameter of grid (line 52):'
  wide+=' grid takes rows, cols'
  # authr sits at the cutoff of the second parameter, and athr one edit past it.
  local cutoff='use(entry, …) gives authr, which is no parameter of entry (line 63):'
  cutoff+=' did you mean author?'
  local below='use(entry, …) gives athr, which is no parameter of entry (line 68):'
  below+=' entry takes title, author'
  # A key as near two or more parameters names each, in the order of the fixture's.
  local tie='use(db, …) gives user4, which is no parameter of db (line 77):'
  tie+=' did you mean user2, user3 or user1?'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_key.py::test_typo project error: ${typo}
test_key.py::test_loose passed
test_key.py::test_star project error: ${star}
test_key.py::test_member::typo project error: ${book}
test_key.py::test_wide project error: ${wide}
test_key.py::test_cutoff project error: ${cutoff}
test_key.py::test_below project error: ${below}
test_key.py::test_tie project error: ${tie}
8 cases: 1 passed, 7 blocked; 7 project errors
rerun 7 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "a key or a value by position of a use(…) of a stock is refused under stock-parameter-set" {
  run -4 --separate-stderr purba test_stock_parameter.py

  local set='[stock-parameter-set] use(Sized, …) sets size, a parameter of the stock Sized'
  local way=': give each value a stock of its own, as a subclass of Sized'
  local place='[value-by-position] use(Sized, …) gives 1 value by position; name it: size=…'
  local two='[stock-parameter-set] use(Two, …) sets size, colour, parameters of the stock Two'
  two+=' (line 36): give each value a stock of its own, as a subclass of Two'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_parameter.py::test_key project error: ${set} (line 13)${way}
test_stock_parameter.py::test_place project error: ${place} (line 18); ${set} (line 18)${way}
test_stock_parameter.py::test_fixture project error: ${set} (line 9)${way}
test_stock_parameter.py::test_case::big project error: ${set} (line 33)${way}
test_stock_parameter.py::test_two project error: ${two}
5 cases: 5 blocked; 5 project errors
rerun 5 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]] || false

  run -4 --separate-stderr purba test_stock_parameter_suppressed.py

  local reason='      reason: each case sizes its own stock'
  local unused='line 15 suppresses stock-parameter-set, which test_plain does not break'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_stock_parameter_suppressed.py::test_case::small passed
    ⚠ suppressed ${set} (line 11)${way}
${reason}
test_stock_parameter_suppressed.py::test_case::big passed
    ⚠ suppressed ${set} (line 12)${way}
${reason}
test_stock_parameter_suppressed.py::test_plain passed
test_stock_parameter_suppressed.py project error: ${unused}
3 cases: 3 passed; 1 project error; 2 suppressed
rerun 1 project error: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}

@test "the faults of one case join on one line, in the order that fixtures walks them" {
  run -4 --separate-stderr purba test_joined.py

  # The walk meets the stock first, then the yield, then cat and the stocked
  # that cat names: an order by kind would put the yield first.
  local line='[value-by-position] use(Sized, …) gives 1 value by position;'
  line+=' name it: size=… (line 28)'
  line+='; [stock-parameter-set] use(Sized, …) sets size, a parameter of the stock'
  line+=' Sized (line 28): give each value a stock of its own, as a subclass of Sized'
  line+='; temp_db, the fixture of db, yields at test_joined.py:10, and purba runs nothing'
  line+=' after a yield: return the value, or make temp_db a class of Samples and'
  line+=' Fingerprints, with the rest in discard'
  line+='; use(cat, …) gives membr, which is no parameter of cat (line 28): cat takes'
  line+=' library'
  line+='; [value-by-position] use(stocked, …) gives 1 value by position;'
  line+=' name it: books=… (line 18)'
  # A fault that stops the walk drops each fault before it.
  local stop='the parameter url of no_default at test_joined.py:22 has no default, and purba'
  stop+=' cannot see which fixture builds it: give url a default,'
  # shellcheck disable=SC2016 # the backticks are words of the line, not a command
  stop+=' `url: str = use(…)`, or a value'
  diff -u - <(printf '%s\n' "${output}") <<LINES || false
test_joined.py::test_joined project error: ${line}
test_joined.py::test_stop project error: ${stop}
2 cases: 2 blocked; 2 project errors
rerun 2 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
LINES
  [[ -z "${stderr}" ]]
}
