use std::{
    cell::OnceCell,
    sync::{LazyLock, OnceLock},
};

use regex::Regex;

pub struct Ctx<'a> {
    // built once per SMS in parse, passed as &Ctx
    pub msg: &'a str,
    pub lower: &'a str,
    pub sender: &'a str,
    pub ts: i64,
}

#[derive(Clone)]
pub enum Rule<T> {
    Pattern {
        guard: fn(&Ctx) -> bool,
        regex: Regex,
        group: &'static str,
        map: fn(&str, &Ctx) -> Option<T>, // clean / reject / reformat; None = try next rule
    },
    Custom(fn(&str) -> Option<T>), // no regex, any procedure
    Fixed {
        cond: fn(&str) -> bool,
        value: T,
    },
}

impl<T: Clone> Rule<T> {
    pub fn pattern(pat: &str, group: &'static str, map: fn(&str, &Ctx) -> Option<T>) -> Self {
        Rule::Pattern {
            guard: |_| true,
            regex: Regex::new(pat).unwrap_or_else(|e| panic!("bad regex {pat}: {e}")),
            group,
            map,
        }
    }

    pub fn pattern_if(
        guard: fn(&Ctx) -> bool,
        pat: &str,
        group: &'static str,
        map: fn(&str, &Ctx) -> Option<T>,
    ) -> Self {
        Rule::Pattern {
            guard,
            regex: Regex::new(pat).unwrap_or_else(|e| panic!("bad regex {pat}: {e}")),
            group,
            map,
        }
    }

    // TODO: make it accepts str->Ctx
    pub fn when(cond: fn(&str) -> bool, value: T) -> Self {
        Self::Fixed { cond, value }
    }

    pub fn extract(&self, ctx: &Ctx) -> Option<T> {
        match self {
            Rule::Pattern {
                guard,
                regex,
                group,
                map,
            } => {
                if !guard(ctx) {
                    return None;
                }
                if group == &"-1" {
                    map(regex.captures(ctx.msg)?.get(1)?.as_str().trim(), ctx)
                } else {
                    map(regex.captures(ctx.msg)?.name(group)?.as_str().trim(), ctx)
                }
            }
            Rule::Custom(f) => f(ctx.msg),
            Rule::Fixed { cond, value } => {
                if cond(ctx.lower) {
                    Some(value.clone())
                } else {
                    None
                }
            }
        }
    }
}

pub fn first<T: Clone>(rules: &[Rule<T>], ctx: &Ctx) -> Option<T> {
    rules.iter().find_map(|r| r.extract(ctx))
}
