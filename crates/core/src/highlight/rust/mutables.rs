//! Finds where a `mut` variable is used, so it can be underlined like in
//! RustRover.
//!
//! A name is not `mut` for the whole file. A new `let` with the same name
//! hides the old one (shadowing), and a binding ends with its `{ }` block.
//! So we walk over the tokens and keep the bindings of every open block.

use super::classify::{next_sig, prev_sig, prev_word};
use super::{Kind, Token};
use std::collections::HashSet;

/// A name and whether it was declared with `mut`.
type Binding<'a> = (&'a str, bool);

/// One `{ … }` block.
#[derive(Default)]
struct Scope<'a> {
    /// Bindings that can be used now.
    visible: Vec<Binding<'a>>,
    /// Bindings of a `let` that waits for its `;`. In
    /// `let guess = guess.trim();` the right side still means the old one.
    waiting: Vec<Binding<'a>>,
    /// How many `(` or `[` are open in this block.
    open_parens: u32,
}

/// Returns the indexes of the tokens that name a `mut` variable.
pub(super) fn mutable_uses(tokens: &[Token]) -> HashSet<usize> {
    let mut found = HashSet::new();
    let mut declared = HashSet::new();
    // The first scope is the code outside every block. It is never removed.
    let mut scopes = vec![Scope::default()];
    // Bindings for the next block: parameters, `for` and `if let`.
    let mut next_block: Vec<Binding> = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        if token.is('{') {
            scopes.push(Scope {
                visible: std::mem::take(&mut next_block),
                ..Scope::default()
            });
        } else if token.is('}') {
            if scopes.len() > 1 {
                scopes.pop();
            }
        } else if token.is('(') || token.is('[') {
            if let Some(scope) = scopes.last_mut() {
                scope.open_parens += 1;
            }
        } else if token.is(')') || token.is(']') {
            if let Some(scope) = scopes.last_mut() {
                scope.open_parens = scope.open_parens.saturating_sub(1);
            }
        } else if token.is(';') {
            if let Some(scope) = scopes.last_mut()
                && scope.open_parens == 0
            {
                let waiting = std::mem::take(&mut scope.waiting);
                scope.visible.extend(waiting);
                next_block.clear();
            }
        } else if token.is_word("let") {
            let in_condition = matches!(prev_word(tokens, i), Some("if" | "while"))
                || prev_sig(tokens, i).is_some_and(|p| tokens[p].is('&'));

            for (index, mutable) in let_bindings(tokens, i) {
                declared.insert(index);

                if mutable {
                    found.insert(index);
                }

                let binding = (tokens[index].text.as_str(), mutable);

                if in_condition {
                    next_block.push(binding);
                } else if let Some(scope) = scopes.last_mut() {
                    scope.waiting.push(binding);
                }
            }
        } else if token.kind == Kind::Ident && !declared.contains(&i) {
            if declares_mut(tokens, i) {
                // A `mut` outside `let`: a parameter, `for` or a closure.
                found.insert(i);
                next_block.push((token.text.as_str(), true));
            } else if is_mutable(&scopes, &token.text) {
                found.insert(i);
            }
        }
    }

    found
}

/// Looks for the closest binding with this name.
fn is_mutable(scopes: &[Scope], name: &str) -> bool {
    scopes
        .iter()
        .rev()
        .flat_map(|scope| scope.visible.iter().rev())
        .find(|(bound, _)| *bound == name)
        .is_some_and(|(_, mutable)| *mutable)
}

/// The names in the pattern of the `let` at `start`, with their `mut` flag.
/// The pattern ends at `=`, `;` or the `:` of a type.
fn let_bindings(tokens: &[Token], start: usize) -> Vec<(usize, bool)> {
    let mut bindings = Vec::new();
    let mut depth = 0_u32;
    let mut i = start;

    while let Some(index) = next_sig(tokens, i) {
        let token = &tokens[index];
        i = index;

        if token.is('(') || token.is('[') || token.is('{') {
            depth += 1;
        } else if token.is(')') || token.is(']') || token.is('}') {
            depth = depth.saturating_sub(1);
        } else if token.is(':') && tokens.get(index + 1).is_some_and(|t| t.is(':')) {
            // `::` is part of a path, such as `Message::Move`.
            i = index + 1;
        } else if depth == 0 && (token.is('=') || token.is(';') || token.is(':')) {
            break;
        } else if is_binding_name(token) {
            // `x:` is a field name and `name(` is not a variable.
            let is_name = !tokens
                .get(index + 1)
                .is_some_and(|t| depth > 0 && t.is(':') || t.is('('));

            if is_name {
                let mutable = prev_word(tokens, index) == Some("mut");
                bindings.push((index, mutable));
            }
        }
    }

    bindings
}

fn is_binding_name(token: &Token) -> bool {
    token.kind == Kind::Ident
        && token
            .text
            .starts_with(|c: char| c.is_lowercase() || c == '_')
        && !matches!(token.text.as_str(), "mut" | "ref")
}

/// Is the token at `i` the name in `mut name`? `&mut x` does not count: it
/// only borrows.
fn declares_mut(tokens: &[Token], i: usize) -> bool {
    let Some(keyword) = prev_sig(tokens, i) else {
        return false;
    };

    let is_borrow = prev_sig(tokens, keyword).is_some_and(|p| {
        tokens[p].is('&') || tokens[p].is('*') || tokens[p].kind == Kind::Lifetime
    });

    tokens[keyword].is_word("mut") && is_binding_name(&tokens[i]) && !is_borrow
}
