//! The drop of a module's tree, with no recursion.

use std::cell::RefCell;
use std::mem;

use ruff_python_ast::visitor::transformer::{
    Transformer, walk_expr, walk_interpolated_string_element, walk_pattern, walk_stmt,
};
use ruff_python_ast::{
    AtomicNodeIndex, Expr, ExprNoneLiteral, InterpolatedStringElement,
    InterpolatedStringLiteralElement, Pattern, PatternMatchAs, Stmt, StmtPass,
};
use ruff_text_size::TextRange;

use crate::Module;

impl Drop for Module {
    // The drop glue of ruff's tree recurses once for each level of nesting,
    // and a module can nest deeper than the stack.
    // https://doc.rust-lang.org/reference/destructors.html
    fn drop(&mut self) {
        let detached = Detached::default();
        detached
            .stmts
            .borrow_mut()
            .extend(mem::take(&mut self.syntax.body));
        while detached.free_last(&detached.exprs, walk_expr)
            || detached.free_last(&detached.stmts, walk_stmt)
            || detached.free_last(&detached.patterns, walk_pattern)
            || detached.free_last(&detached.elements, walk_interpolated_string_element)
        {}
    }
}

/// The nodes taken out of a tree that is being freed.
#[derive(Default)]
struct Detached {
    exprs: RefCell<Vec<Expr>>,
    stmts: RefCell<Vec<Stmt>>,
    patterns: RefCell<Vec<Pattern>>,
    elements: RefCell<Vec<InterpolatedStringElement>>,
}

impl Detached {
    /// Moves the children of the last node of `nodes` onto the lists, and frees
    /// that node. Gives `false` when `nodes` is empty.
    fn free_last<T>(&self, nodes: &RefCell<Vec<T>>, walk: fn(&Self, &mut T)) -> bool {
        let last = nodes.borrow_mut().pop();
        let Some(mut node) = last else {
            return false;
        };
        walk(self, &mut node);
        true
    }
}

impl Transformer for Detached {
    fn visit_expr(&self, expr: &mut Expr) {
        let leaf = Expr::NoneLiteral(ExprNoneLiteral::default());
        self.exprs.borrow_mut().push(mem::replace(expr, leaf));
    }

    fn visit_stmt(&self, stmt: &mut Stmt) {
        let leaf = Stmt::Pass(StmtPass {
            node_index: AtomicNodeIndex::default(),
            range: TextRange::default(),
        });
        self.stmts.borrow_mut().push(mem::replace(stmt, leaf));
    }

    fn visit_pattern(&self, pattern: &mut Pattern) {
        let leaf = Pattern::MatchAs(PatternMatchAs {
            node_index: AtomicNodeIndex::default(),
            range: TextRange::default(),
            pattern: None,
            name: None,
        });
        self.patterns.borrow_mut().push(mem::replace(pattern, leaf));
    }

    fn visit_interpolated_string_element(&self, element: &mut InterpolatedStringElement) {
        let leaf = InterpolatedStringElement::Literal(InterpolatedStringLiteralElement {
            range: TextRange::default(),
            node_index: AtomicNodeIndex::default(),
            value: Box::default(),
        });
        self.elements.borrow_mut().push(mem::replace(element, leaf));
    }
}
