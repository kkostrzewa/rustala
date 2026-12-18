//! Variable states (`output x content integer state a state b`), lowered
//! before code generation: each state becomes a scope variable of its own,
//! and every reference names the state it reads, as Catala resolves them.
//!
//! - The first state takes the variable's input side (`input`, `context`),
//!   the last its output side. The last state keeps the variable's name, so
//!   that a caller reads it as `sub.x`; the others are named `x__state`.
//! - Each definition says which state it defines: `definition x state a ...`.
//! - Inside a definition of state `b`, `x` is the previous state. Elsewhere
//!   `x` is the last state, and `x state a` a given one.

use std::collections::{HashMap, HashSet};

use syn::{Error, Ident, Result};

use crate::ast::*;

/// A variable's states in order, each with its name in the generated code.
type States = Vec<(Ident, Ident)>;

/// Per scope: every declared variable, and the variables with states.
type ScopeInfo = (HashSet<String>, HashMap<String, (Ident, States)>);

/// The scope variables of one scope, as references to them resolve.
struct ScopeStates<'a> {
    /// Every variable declared in the scope.
    vars: HashSet<String>,
    /// The variables with states.
    states: &'a HashMap<String, (Ident, States)>,
}

pub fn lower(program: &mut Program) -> Result<()> {
    let mut by_scope: HashMap<String, ScopeInfo> = HashMap::new();
    for item in &mut program.items {
        if let Item::ScopeDecl(decl) = item {
            let names = decl.vars.iter().map(|v| v.name.to_string()).collect();
            let states = lower_decl(decl)?;
            by_scope.insert(decl.name.to_string(), (names, states));
        }
    }
    let empty = HashMap::new();
    for item in &mut program.items {
        match item {
            Item::ScopeBlock(block) => {
                let (vars, states) = match by_scope.get(&block.name.to_string()) {
                    Some((vars, states)) => (vars.clone(), states),
                    // Undeclared scopes are reported by code generation.
                    None => (HashSet::new(), &empty),
                };
                let cx = ScopeStates { vars, states };
                for def in &mut block.definitions {
                    lower_def(def, &cx)?;
                }
                for assertion in &mut block.assertions {
                    resolve(&mut assertion.check, &[], None, &cx)?;
                }
            }
            Item::TopDef(t) => {
                let cx = ScopeStates { vars: HashSet::new(), states: &empty };
                let params: Vec<Ident> = match &t.ty {
                    Type::Function(params, _) => params.iter().map(|(n, _)| n.clone()).collect(),
                    _ => Vec::new(),
                };
                resolve(&mut t.body, &params, None, &cx)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Replaces each variable with states by one variable per state, and
/// returns the states of each.
fn lower_decl(decl: &mut ScopeDecl) -> Result<HashMap<String, (Ident, States)>> {
    let mut out = HashMap::new();
    let mut vars = Vec::new();
    for var in std::mem::take(&mut decl.vars) {
        if var.states.is_empty() {
            vars.push(var);
            continue;
        }
        for (i, state) in var.states.iter().enumerate() {
            if let Some(first) = var.states[..i].iter().find(|s| *s == state) {
                let mut err = Error::new(
                    first.span(),
                    "There are two states with the same name for the same variable: this is ambiguous. Please change the name of either states.",
                );
                err.combine(Error::new(state.span(), format!("Second instance of state \"{state}\"")));
                return Err(err);
            }
        }
        let n = var.states.len();
        let mut states = Vec::new();
        for (i, state) in var.states.iter().enumerate() {
            let (first, last) = (i == 0, i == n - 1);
            let name = if last { var.name.clone() } else { Ident::new(&format!("{}__{}", var.name, state), state.span()) };
            let input = first && var.kind == VarKind::Input;
            let output = last && var.is_output();
            let kind = if input {
                VarKind::Input
            } else if output {
                VarKind::Output
            } else {
                VarKind::Internal
            };
            vars.push(ScopeVar {
                kind,
                context: first && var.context,
                condition: var.condition,
                input_output: input && output,
                name: name.clone(),
                ty: var.ty.clone(),
                states: Vec::new(),
                state_of: Some((var.name.clone(), state.clone())),
            });
            states.push((state.clone(), name));
        }
        out.insert(var.name.to_string(), (var.name.clone(), states));
    }
    decl.vars = vars;
    Ok(out)
}

fn lower_def(def: &mut Def, cx: &ScopeStates) -> Result<()> {
    let mut inside = None;
    if def.subscope.is_some() {
        if let Some(state) = &def.state {
            return Err(Error::new(state.span(), "Only variables of the current scope have states that can be defined."));
        }
    } else if let Some((declared, states)) = cx.states.get(&def.variable.to_string()) {
        let Some(state) = &def.state else {
            let mut err = Error::new(
                def.variable.span(),
                format!("This definition does not indicate which state has to be considered for variable {}.", def.variable),
            );
            err.combine(Error::new(declared.span(), "Variable declaration"));
            return Err(err);
        };
        let Some(index) = states.iter().position(|(s, _)| s == state) else {
            let mut err = Error::new(
                state.span(),
                format!("This identifier is not a state declared for variable {}.", def.variable),
            );
            err.combine(Error::new(declared.span(), "Variable declaration"));
            return Err(err);
        };
        inside = Some((def.variable.to_string(), index));
        // The state's own name, at the place the definition names it.
        def.variable = Ident::new(&states[index].1.to_string(), def.variable.span());
    } else if let Some(state) = &def.state {
        if cx.vars.contains(&def.variable.to_string()) {
            return Err(Error::new(state.span(), format!("Variable {} does not define states.", def.variable)));
        }
    }
    let params = def.params.clone().unwrap_or_default();
    let inside = inside.as_ref().map(|(v, i)| (v.as_str(), *i));
    if let Some(condition) = &mut def.condition {
        resolve(condition, &params, inside, cx)?;
    }
    resolve(&mut def.consequence, &params, inside, cx)
}

/// Points each reference in `e` to the state it reads. `inside` is the
/// variable and state being defined, if `e` defines one.
fn resolve(e: &mut Expr, params: &[Ident], inside: Option<(&str, usize)>, cx: &ScopeStates) -> Result<()> {
    // References to scope variables, as opposed to names bound in `e`.
    let free: HashSet<*const Ident> = {
        let mut bound: Vec<&Ident> = params.iter().collect();
        let mut out = Vec::new();
        e.free_variables(&mut bound, &mut out);
        out.into_iter().map(|i| i as *const Ident).collect()
    };
    walk(e, &free, inside, cx)
}

fn walk(e: &mut Expr, free: &HashSet<*const Ident>, inside: Option<(&str, usize)>, cx: &ScopeStates) -> Result<()> {
    match e {
        Expr::Var(name) if free.contains(&(name as *const Ident)) => {
            if let Some((var, index)) = inside.filter(|(var, _)| name == var) {
                if index == 0 {
                    return Err(Error::new(name.span(), "The definition of the initial state of this variable refers to itself."));
                }
                let (_, states) = &cx.states[var];
                *name = Ident::new(&states[index - 1].1.to_string(), name.span());
            }
        }
        Expr::State(name, state) => {
            if !free.contains(&(name as *const Ident)) {
                return Err(Error::new(state.span(), format!("{name} is a local variable, it has no states.")));
            }
            let Some((declared, states)) = cx.states.get(&name.to_string()) else {
                return Err(Error::new(
                    state.span(),
                    if cx.vars.contains(&name.to_string()) {
                        format!("Variable {name} does not define states.")
                    } else {
                        "Access to intermediate states is only allowed for variables of the current scope.".to_string()
                    },
                ));
            };
            if inside.is_some_and(|(var, _)| name == var) {
                return Err(Error::new(
                    state.span(),
                    "Referring to a previous state of the variable being defined is not supported at the moment.",
                ));
            }
            let Some((_, target)) = states.iter().find(|(s, _)| s == state) else {
                let names: Vec<String> = states.iter().map(|(s, _)| format!("\"{s}\"")).collect();
                let mut err = Error::new(
                    state.span(),
                    format!("Reference to unknown variable state. The states of {name} are {}.", names.join(", ")),
                );
                err.combine(Error::new(declared.span(), "Variable defined here"));
                return Err(err);
            };
            *e = Expr::Var(Ident::new(&target.to_string(), name.span()));
            return Ok(());
        }
        _ => {}
    }
    for child in e.children_mut() {
        walk(child, free, inside, cx)?;
    }
    Ok(())
}
