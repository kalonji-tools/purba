//! The `case(…)` of a module, as selection reads it from the module's text.

use std::collections::HashMap;

use purba_parsing::Binding;
use ruff_python_ast::{Expr, Stmt};
use ruff_text_size::{Ranged, TextRange};

/// The name of its own of the `case(…)` at `call`, which `statement` holds.
/// `statement` sits at the module's level, outside any block. `bound` gives
/// each place where the module binds a name.
///
/// A `case(…)` has a name of its own when `statement` binds the call itself,
/// and no other value, to one name, and the module binds that name at no other
/// place.
pub fn own_name<'m>(
    statement: &'m Stmt,
    call: TextRange,
    bound: &HashMap<&str, Vec<Binding>>,
) -> Option<&'m str> {
    let (target, value) = match statement {
        Stmt::Assign(assign) => match assign.targets.as_slice() {
            [target] => (target, &*assign.value),
            _ => return None,
        },
        Stmt::AnnAssign(assign) => (&*assign.target, assign.value.as_deref()?),
        _ => return None,
    };
    let Expr::Name(target) = target else {
        return None;
    };
    let name = target.id.as_str();
    let once = bound.get(name).is_some_and(|places| places.len() == 1);
    (value.range() == call && once).then_some(name)
}

#[cfg(test)]
mod tests {
    use purba_parsing::Facts;
    use ruff_text_size::{Ranged, TextRange, TextSize};

    use super::own_name;

    /// The call by which each row writes a case.
    const CALL: &str = "case(t)";

    /// Checks that each `case(t)` in the module `source` has `expected` as its
    /// name of its own.
    fn row(source: &str, expected: Option<&str>) {
        let path = std::env::temp_dir().join(format!("purba_own_name_{}.py", std::process::id()));
        std::fs::write(&path, source).expect("the row writes its module");
        let module = purba_parsing::parse(&path).expect("the module of the row parses");
        let facts = Facts::of(&module);
        let calls: Vec<usize> = source.match_indices(CALL).map(|(at, _)| at).collect();
        assert!(!calls.is_empty(), "{source:?} holds {CALL}");
        for at in calls {
            let start = TextSize::try_from(at).expect("a row is short");
            let call = TextRange::at(start, TextSize::of(CALL));
            let statement = module
                .syntax()
                .body
                .iter()
                .find(|statement| statement.range().contains_range(call))
                .expect("a statement at the module's level holds each call");
            assert_eq!(
                own_name(statement, call, facts.bindings()),
                expected,
                "the name of its own of the {CALL} at {at} of {source:?}"
            );
        }
    }

    #[test]
    fn a_case_has_a_name_of_its_own_only_where_one_name_alone_binds_it() {
        // A case that one assignment binds to one name has that name.
        // fails when: the body gives `None` for an assignment to one name.
        row("ann = case(t)\n", Some("ann"));

        // Each case of a name that the module binds again has no name.
        // fails when: the check of `bound` goes, so a name bound again counts.
        row("ann = case(t)\nann = case(t)\n", None);

        // A case that no name binds has no name.
        // fails when: the body gives a name for a statement that is no assignment.
        row("case(t)\n", None);

        // A case that two names bind has no name.
        // fails when: the body takes the first name of an assignment to two.
        row("a = b = case(t)\n", None);

        // A case that a comprehension builds has no name, though one name
        // binds the list.
        // fails when: the check that the value is the call itself goes.
        row("rows = [case(t) for _ in ()]\n", None);

        // A case under a statement has no name, though one name binds it in
        // the block.
        // fails when: the body enters the block of an `if` for its assignment.
        row("if X:\n    ann = case(t)\n", None);

        // An assignment with an annotation binds one name too.
        // fails when: the body reads an assignment with no annotation alone.
        row("ann: object = case(t)\n", Some("ann"));
    }
}
