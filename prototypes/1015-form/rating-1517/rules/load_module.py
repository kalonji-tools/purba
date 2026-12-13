def load_lines(error: BaseException, path: Path) -> list[str]:
    """The lines under the project error of a test file whose import raised: the line at the top of
    the file that ran when the raise came."""
    real, found = os.path.realpath(path), None
    entry = error.__traceback__
    while entry is not None:
        code = entry.tb_frame.f_code
        if code.co_name == "<module>" and os.path.realpath(code.co_filename) == real:
            found = entry.tb_lineno
        entry = entry.tb_next
    return [] if found is None else [f"at {rel(path)}:{found}"]
