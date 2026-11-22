/*
 * Experimental struct `Cond` for Rule.gaurd as an alternative to closures
 */
use crate::utils::StringExt;

pub enum Cond {
    Has(&'static str),
    And(Box<Cond>, Box<Cond>),
    Or(Box<Cond>, Box<Cond>),
    Not(Box<Cond>),
}

pub fn has(w: &'static str) -> Cond {
    Cond::Has(w)
}

pub fn all(ws: &[&'static str]) -> Cond {
    ws.iter()
        .map(|w| has(w))
        .reduce(|a, b| a & b)
        .expect("empty all()")
}
pub fn any(ws: &[&'static str]) -> Cond {
    ws.iter()
        .map(|w| has(w))
        .reduce(|a, b| a | b)
        .expect("empty any()")
}

impl std::ops::BitAnd for Cond {
    type Output = Cond;
    fn bitand(self, r: Cond) -> Cond {
        Cond::And(Box::new(self), Box::new(r))
    }
}
impl std::ops::BitOr for Cond {
    type Output = Cond;
    fn bitor(self, r: Cond) -> Cond {
        Cond::Or(Box::new(self), Box::new(r))
    }
}
impl std::ops::Not for Cond {
    type Output = Cond;
    fn not(self) -> Cond {
        Cond::Not(Box::new(self))
    }
}

impl Cond {
    pub fn test(&self, m: &str) -> bool {
        match self {
            Cond::Has(w) => m.contains_ignore_case(w),
            Cond::And(a, b) => a.test(m) && b.test(m),
            Cond::Or(a, b) => a.test(m) || b.test(m),
            Cond::Not(c) => !c.test(m),
        }
    }
}
