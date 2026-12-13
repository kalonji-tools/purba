def load_lines(error: BaseException, path: Path) -> list[str]:
    """The lines under the project error of a test file whose import raised: the innermost frame of
    the raise outside Python's standard library. A file named in angle brackets counts as the
    standard library's. The path is relative to the folder of the run, or absolute outside it."""
    library = tuple(
        os.path.realpath(sysconfig.get_paths()[k]) + "/" for k in ("stdlib", "platstdlib")
    )
    found = None
    entry = error.__traceback__
    while entry is not None:
        code = entry.tb_frame.f_code
        file = os.path.realpath(code.co_filename)
        if not code.co_filename.startswith("<") and (
            "-packages/" in file or not file.startswith(library)
        ):
            found = (code, entry.tb_lineno, file)
        entry = entry.tb_next
    if found is None:
        return []
    code, line, file = found
    shown = file.removeprefix(os.path.realpath(".") + "/")
    kind = "raised inside the generator" if code.co_flags & inspect.CO_GENERATOR else "raised in"
    return [f"{kind} {code.co_name}() at {shown}:{line}"]
