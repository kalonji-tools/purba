**Probe: the tests of step 3, at `584644c2`**, on the code before the change.

```console
$ git rev-parse --short HEAD
584644c2
$ mise exec -- cargo test -p purba-query --test alias
error[E0599]: no method named `nearest` found for struct `Aliases` in the current scope
   --> crates/query/tests/alias.rs:270:17
error[E0599]: no method named `nearest` found for struct `Aliases` in the current scope
   --> crates/query/tests/alias.rs:293:61
error[E0599]: no method named `nearest` found for struct `Aliases` in the current scope
   --> crates/query/tests/alias.rs:279:28
error[E0599]: no method named `nearest` found for struct `Aliases` in the current scope
   --> crates/query/tests/alias.rs:284:41
error: could not compile `purba-query` (test "alias") due to 4 previous errors
$ mise exec -- cargo test -p purba-selection --test platform a_bare_word_of_a_platform
test a_bare_word_of_a_platform_names_no_alias_of_the_project ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
```

The tie fails for the reason of step 1: `main` has no `Aliases::nearest` (`alias.rs:293`). The bare word of a platform passes: it holds the line of the code before the change.
