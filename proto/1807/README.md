# PROTOTYPE (#1807), throwaway: an interrupt while cases run side by side

It answers [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807), on top of the guard's prototype for cases side by side.

`PURBA_PROTO_GROUP=one` turns it on:

- Each process of the run stays in purba's process group.
- Each zygote, case, replay and reader writes its pid on a page that the run shares.
- The first process that an interrupt reaches signals each other pid on the page, once.
- At a second interrupt, purba sends SIGKILL to each pid on the page.
- After an interrupt, the zygote starts no case, and a case starts no reader. A test that never started is unreached.

Without it, each case has a process group of its own, as the joint prototype built it.

`python -I probe.py <purba>` runs each scenario on both designs, each in a terminal of its own. Linux only. `raw/` holds its output.
In `raw/`, the home folder reads `~`, and the wheel is that of `ddf6ac74`.
