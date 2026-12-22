//! A bounded numeric grammar. There is no evaluation of host code.
use std::f64::consts::{E, PI, TAU};

/// Constants, arithmetic, comparisons, conditionals and named math functions.
/// Applications may provide field-local variables such as x and y.
pub fn expression(source: &str, variables: &[(&str, f64)]) -> Option<f64> {
    if source.len() > 2048 || !source.is_ascii() {
        return None;
    }
    let mut parser = Parser {
        remaining: source.trim(),
        variables,
        budget: 256,
    };
    let result = parser.parse(0, true)?;
    (parser.remaining.is_empty() && result.is_finite()).then_some(result)
}

struct Parser<'a> {
    remaining: &'a str,
    variables: &'a [(&'a str, f64)],
    budget: u16,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        let s = self.remaining;
        let Some(first) = s.as_bytes().first() else {
            return "";
        };
        if first.is_ascii_alphabetic() || *first == b'_' {
            return &s[..s
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count()];
        }
        if first.is_ascii_digit() || *first == b'.' {
            let mut len = 0;
            for (i, c) in s.bytes().enumerate() {
                if c.is_ascii_digit()
                    || matches!(c, b'.' | b'e' | b'E')
                    || (matches!(c, b'+' | b'-') && matches!(s.as_bytes()[i - 1], b'e' | b'E'))
                {
                    len += 1
                } else {
                    break;
                }
            }
            return &s[..len];
        }
        for op in ["**", "//", "<=", ">=", "!=", "=="] {
            if s.starts_with(op) {
                return op;
            }
        }
        &s[..1]
    }
    fn next(&mut self) -> Option<&'a str> {
        self.budget = self.budget.checked_sub(1)?;
        let token = self.peek();
        self.remaining = self.remaining.get(token.len()..)?.trim_start();
        (!token.is_empty()).then_some(token)
    }
    fn take(&mut self, token: &str) -> bool {
        self.peek() == token && self.next().is_some()
    }
    fn atom(&mut self, active: bool) -> Option<f64> {
        let token = self.next()?;
        match token {
            "(" => {
                let n = self.parse(0, active)?;
                self.take(")").then_some(n)
            }
            "+" => self.parse(7, active),
            "-" => Some(-self.parse(7, active)?),
            "not" => Some(bit(self.parse(3, active)? == 0.)),
            name if self.take("(") => {
                let mut args = vec![self.parse(0, active)?];
                while self.take(",") {
                    args.push(self.parse(0, active)?)
                }
                if !self.take(")") {
                    return None;
                }
                function(name, &args)
            }
            "pi" => Some(PI),
            "tau" => Some(TAU),
            "e" => Some(E),
            "True" => Some(1.),
            "False" => Some(0.),
            key => self
                .variables
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, v)| *v)
                .or_else(|| key.parse::<f64>().ok().filter(|n| n.is_finite())),
        }
    }

    // Postpone arithmetic failure until the chosen branch is known.
    fn parse(&mut self, min: u8, active: bool) -> Option<f64> {
        let mut value = self.atom(active)?;
        let mut valid = value.is_finite();
        loop {
            let level = match self.peek() {
                "or" => 1,
                "and" => 2,
                "==" | "!=" | ">" | "<" | ">=" | "<=" => 3,
                "+" | "-" => 4,
                "*" | "/" | "//" | "%" => 5,
                "^" | "**" => 7,
                _ => break,
            };
            if level < min {
                break;
            }
            if level == 3 {
                let mut last = value;
                let mut ok = true;
                while matches!(self.peek(), "==" | "!=" | ">" | "<" | ">=" | "<=") {
                    let op = self.next()?;
                    let right = self.parse(4, active && ok)?;
                    if ok {
                        valid &= right.is_finite()
                    }
                    ok &= match op {
                        "==" => last == right,
                        "!=" => last != right,
                        ">" => last > right,
                        "<" => last < right,
                        ">=" => last >= right,
                        _ => last <= right,
                    };
                    last = right;
                }
                value = bit(ok);
                continue;
            }
            let op = self.next()?;
            let skip = (op == "and" && value == 0.) || (op == "or" && value != 0.);
            let rhs = self.parse(if level == 7 { level } else { level + 1 }, active && !skip)?;
            if skip {
                continue;
            }
            value = match op {
                "+" => value + rhs,
                "-" => value - rhs,
                "*" => value * rhs,
                "/" => value / rhs,
                "//" => (value / rhs).floor(),
                "%" => value % rhs,
                "**" | "^" => value.powf(rhs),
                _ => rhs,
            };
            valid &= value.is_finite() && rhs.is_finite();
        }
        if min == 0 && self.take("if") {
            let test = self.parse(1, active)?;
            if !self.take("else") {
                return None;
            }
            let other = self.parse(0, active && test == 0.)?;
            if !test.is_finite() {
                return Some(f64::NAN);
            }
            if test == 0. {
                return Some(other);
            }
        }
        Some(if !active {
            0.
        } else if valid {
            value
        } else {
            f64::NAN
        })
    }
}

fn bit(value: bool) -> f64 {
    if value { 1. } else { 0. }
}

fn function(name: &str, args: &[f64]) -> Option<f64> {
    let value = match (name, args) {
        ("min", values) => values.iter().copied().reduce(f64::min)?,
        ("max", values) => values.iter().copied().reduce(f64::max)?,
        ("abs" | "fabs", [x]) => x.abs(),
        ("ceil", [x]) => x.ceil(),
        ("floor", [x]) => x.floor(),
        ("trunc" | "int", [x]) => x.trunc(),
        ("round", [x]) => x.round(),
        ("radians", [x]) => x.to_radians(),
        ("degrees", [x]) => x.to_degrees(),
        ("sin", [x]) => x.sin(),
        ("cos", [x]) => x.cos(),
        ("tan", [x]) => x.tan(),
        ("asin", [x]) => x.asin(),
        ("acos", [x]) => x.acos(),
        ("atan", [x]) => x.atan(),
        ("atan2", [x, y]) => x.atan2(*y),
        ("exp", [x]) => x.exp(),
        ("sqrt", [x]) => x.sqrt(),
        ("pow", [x, y]) => x.powf(*y),
        ("log", [x]) => x.ln(),
        ("log", [x, b]) => x.log(*b),
        ("fmod", [x, y]) => x % y,
        ("lerp", [x, y, t]) => x + (y - x) * t,
        ("clamp", [x]) => x.clamp(0., 1.),
        ("clamp", [x, l, h]) => x.min(*h).max(*l),
        ("smoothstep", [a, b, x]) if a != b => {
            let t = ((x - a) / (b - a)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        }
        ("smoothstep", [_, _, _]) => f64::NAN,
        _ => return None,
    };
    Some(if args.iter().all(|n| n.is_finite()) {
        value
    } else {
        f64::NAN
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_math() {
        for (s, n) in [
            ("2*pi", TAU),
            ("min(4, 3)+round(1.7)", 5.),
            ("1e-3 * 50", 0.05),
            ("x if 1<x<8 else 1/0", 3.),
            ("1/0 if False else 2", 2.),
            ("-2**2", -4.),
            ("2^3^2", 512.),
            ("0 and 1/0", 0.),
            ("3 or 1/0", 3.),
        ] {
            assert_eq!(expression(s, &[("x", 3.)]), Some(n), "{s}");
        }
    }
    #[test]
    fn bad_edits() {
        for s in [
            "1/0",
            "sqrt(-1)",
            "min(2, 0/0)",
            "x.func()",
            "1+",
            "0.1.3",
            ";",
            "1e309",
            "3 4",
            "1 if 2",
            "é",
        ] {
            assert!(expression(s, &[]).is_none(), "{s}")
        }
        assert!(expression(&"-".repeat(500), &[]).is_none());
    }
}
