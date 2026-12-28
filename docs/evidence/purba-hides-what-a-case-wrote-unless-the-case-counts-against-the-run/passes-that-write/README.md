# How many passing tests write

`noise_plugin.py` is a plugin of pytest that counts what each case wrote. It ran under pytest 9.2.0 on 2026-12-27, once for each suite, with the path of the output file in `NOISE_OUT`. Each `.json` is the output of one suite.

The six suites hold 27,358 passing cases. 321 of them write, 910 lines in all, and rich writes 848 of those lines.
