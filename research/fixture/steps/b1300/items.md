# Known items of b1300 (spec-1300.md, agreed 2026-11-30T12:56Z), judged on the diff b110d3a5..head
G1 mise run check exits 0. G2 mise run lint exits 0. G3 mise run test exits 0.
1. Before a fork of a test's process and of a reader, purba saves SIGCHLD's disposition with sigaction and sets SIG_DFL.
2. The child puts the saved disposition back before it runs anything else.
3. The parent puts it back after waitpid reaps the child.
4. wait gives io::Result<c_int>, with the error when waitpid fails with any error but EINTR.
5. ECHILD gives the two [reaped] lines of form B, for a reader and for a test's process, as project errors.
6. Any other error of waitpid is an internal error.
7. Zygote::wait: gone no longer names an exit code that no process gave.
8. The record: row 7 gets "a process that purba forked and cannot wait for" (or the agreed wording), and L39 and L90 get the same member.
9. kinds.bats test 1: SIG_IGN before the first expectation prints the control's lines, and the run exits 1.
10. kinds.bats test 2: SIGKILL in a module that ignores SIGCHLD prints "died by SIGKILL".
11. kinds.bats test 3: the two hook cases (reader, module) print the two lines.
