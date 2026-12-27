## Answer

Yes, with one change: purba puts the filters back as the import ends, and not only after a statement ([the findings](https://github.com/kalonji-tools/purba/issues/1864#issuecomment-8127473823)).

- **A library that adds a filter as it loads blocks no test, and its filter changes no result.** After a statement alone, a warning still hides when the import and the warning sit in one statement or one reading, and a `warns` that holds both fails.
- **purba refuses each filter that the test module's own code adds,** by a function of `warnings` or by a change to the list. In a case, its line names the line that added it. The change to the list is refused since `05dd64bb`; the first post of this answer held that it already was. `main` lets such a filter hide a warning in five kinds of place, not the two that this issue named.
- **A tester meets a warning that a library hid only where a call gives it.** A usual call of 11 libraries gives none.
- **It costs nothing that the runs show.**
- **Two cases escape, each inside one statement:** a module that `importlib.util.LazyLoader` loads and that then warns, and a library's function that adds a filter and then warns.

Nothing is built. [Does a library that adds a warning filter as it loads, as numpy does, block each test that imports it?](https://github.com/kalonji-tools/purba/issues/1831) decides, and also decides whether purba refuses a filter that a library adds when the test calls it.