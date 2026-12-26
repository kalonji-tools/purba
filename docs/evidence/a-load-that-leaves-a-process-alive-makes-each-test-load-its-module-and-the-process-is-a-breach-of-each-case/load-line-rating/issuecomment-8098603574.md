## Resolved

On "what the line tells", the words that name the load scored higher where the load started the process: 3.00 beside 2.00 when the server starts at the module's top, and 3.67 beside 3.00 for a `Popen` at the top that nothing ends ([findings](https://github.com/kalonji-tools/purba/issues/1838#issuecomment-8098596402)). Each of the three raters found that "the case left a process alive" sends the tester to test bodies that start nothing. Where a fixture started the process, both versions print the same line, at 3.67. pytest scored 1.00 and oxitest at most 2.33.

Neither version gives a line number or says what to change.

A load that fails leaves its process alive, and no line says so.

The person decides. [Does purba see a process that a module's load leaves alive?](https://github.com/kalonji-tools/purba/issues/1784) now picks the words of its line.

