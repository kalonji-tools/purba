//! The switches of a test: `@purba.known_failure("reason")`,
//! `# purba: known_failure[reason]`, and `@purba.skip_if(condition, "reason")`.
//! A throwaway prototype of a blind rating.

use ruff_python_ast::name::UnqualifiedName;
use ruff_python_ast::{Decorator, Expr};

pub const KNOWN_FAILURE: &str = "purba.known_failure";
pub const SKIP_IF: &str = "purba.skip_if";

/// Whether `decorator` is one of purba's switches.
pub fn is_switch(decorator: &Decorator) -> bool {
    matches!(name(decorator).as_deref(), Some(KNOWN_FAILURE | SKIP_IF))
}

fn name(decorator: &Decorator) -> Option<String> {
    let Expr::Call(call) = &decorator.expression else {
        return UnqualifiedName::from_expr(&decorator.expression).map(|name| name.to_string());
    };
    UnqualifiedName::from_expr(&call.func).map(|name| name.to_string())
}

/// What the decorators of a test switch: the reason of its known failure,
/// whether it carries `skip_if`, and the words of each fault.
#[derive(Default)]
pub struct Switches {
    pub known_failure: Option<String>,
    pub skip_if: bool,
    pub faults: Vec<String>,
}

/// The switches of `decorators`.
pub fn of(decorators: &[Decorator]) -> Switches {
    let mut switches = Switches::default();
    for decorator in decorators {
        match name(decorator).as_deref() {
            Some(KNOWN_FAILURE) => {
                let reason = reason_at(decorator, 0, 1);
                if reason.is_none() {
                    switches.faults.push(
                        "the reason of known_failure is a string literal that is not empty, \
                         as @purba.known_failure(\"<reason>\")"
                            .to_owned(),
                    );
                }
                if switches.known_failure.is_some() {
                    switches
                        .faults
                        .push("the test carries known_failure twice".to_owned());
                }
                switches.known_failure = Some(reason.unwrap_or_default());
            }
            Some(SKIP_IF) => {
                if switches.skip_if {
                    switches.faults.push(
                        "skip_if stands twice on the test; join the conditions with or, \
                         under one reason"
                            .to_owned(),
                    );
                }
                if reason_at(decorator, 1, 2).is_none() {
                    switches.faults.push(
                        "the reason of skip_if is no string literal with text, \
                         such as \"needs a POSIX pipe\""
                            .to_owned(),
                    );
                }
                if let Expr::Call(call) = &decorator.expression
                    && call
                        .arguments
                        .args
                        .first()
                        .is_some_and(Expr::is_literal_expr)
                {
                    switches
                        .faults
                        .push("the condition of skip_if is a literal".to_owned());
                }
                switches.skip_if = true;
            }
            _ => {}
        }
    }
    switches
}

/// The string literal that is not empty at the position `at` of the call
/// `decorator`, which takes `count` positional arguments and no keyword.
fn reason_at(decorator: &Decorator, at: usize, count: usize) -> Option<String> {
    let Expr::Call(call) = &decorator.expression else {
        return None;
    };
    if call.arguments.args.len() != count || !call.arguments.keywords.is_empty() {
        return None;
    }
    match &call.arguments.args[at] {
        Expr::StringLiteral(text) if !text.value.to_str().is_empty() => {
            Some(text.value.to_str().to_owned())
        }
        _ => None,
    }
}
