def load_lines(error: BaseException, path: Path) -> list[str]:
    """The lines under the project error of a test file whose import raised: the line at the top of
    the file that ran when the raise came, then the innermost frame of the raise outside Python's
    standard library when it is another frame. A file named in angle brackets counts as the
    standard library's. The path is relative to the folder of the run, or absolute outside it."""
    library = tuple(
        os.path.realpath(sysconfig.get_paths()[k]) + "/" for k in ("stdlib", "platstdlib")
    )
    real, top, inner = os.path.realpath(path), None, None
    entry = error.__traceback__
    while entry is not None:
        code = entry.tb_frame.f_code
        file = os.path.realpath(code.co_filename)
        if code.co_name == "<module>" and file == real:
            top = entry
        if not code.co_filename.startswith("<") and (
            "-packages/" in file or not file.startswith(library)
        ):
            inner = entry
        entry = entry.tb_next
    lines = [] if top is None else [f"at {rel(path)}:{top.tb_lineno}"]
    if inner is not None and inner is not top:
        code = inner.tb_frame.f_code
        shown = os.path.realpath(code.co_filename).removeprefix(os.path.realpath(".") + "/")
        kind = "raised inside the generator" if code.co_flags & inspect.CO_GENERATOR else "raised in"
        lines.append(f"{kind} {code.co_name}() at {shown}:{inner.tb_lineno}")
    return lines
