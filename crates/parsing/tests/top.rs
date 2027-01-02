fn top(text: &str) -> Vec<String> {
    let module = purba_parsing::parse_source(text.to_owned()).expect("the module parses");
    purba_parsing::top_imports(&module)
}

#[test]
fn the_imports_at_the_top_come_in_order_and_each_one_once() {
    let text = concat!(
        "import click\n",
        "import rich.table as table, click\n",
        "from attrs import define, field\n",
    );

    assert_eq!(top(text), ["click", "rich.table", "attrs"]);
}

#[test]
fn a_docstring_and_an_import_from_future_end_no_list() {
    let text = concat!(
        "\"\"\"The tests of a table.\"\"\"\n",
        "from __future__ import annotations\n",
        "import click\n",
    );

    assert_eq!(top(text), ["click"]);
}

#[test]
fn each_other_statement_ends_the_list() {
    for statement in [
        "TOP = None",
        "if flag:\n    import rich",
        "try:\n    import rich\nexcept ImportError:\n    pass",
        "from . import helpers",
        "from .helpers import build",
        "\"a text that is no docstring\"",
    ] {
        let text = format!("import click\n{statement}\nimport attrs\n");

        assert_eq!(top(&text), ["click"], "{statement}");
    }
}

#[test]
fn a_module_with_no_import_shares_nothing() {
    assert_eq!(top("def test_one() -> None:\n    pass\n"), [""; 0]);
}
