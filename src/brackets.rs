//! Bracket conventions shared by every displayed formula.
//!
//! Brackets that enclose other brackets change shape from the inside out:
//! ( ) first, then { }, then [ ], as in {(−2)^{n−1}−1} or [{(n+1)}…].
//! Brackets inside a superscript or subscript are a separate level, because
//! they are typeset apart from the surrounding formula.

use num_traits::{One, Signed};

const SHAPES: [(&str, &str); 3] = [("(", ")"), ("\\{", "\\}"), ("[", "]")];
const TEXT_SHAPES: [(&str, &str); 3] = [("(", ")"), ("{", "}"), ("[", "]")];

/// Constructs that are taller than a line, so that brackets around them are
/// sized with `\left` and `\right`.
const TALL: [&str; 5] = ["\\frac", "\\dfrac", "\\sum", "\\prod", "\\binom"];

fn shape(level: usize, shapes: &[(&'static str, &'static str); 3]) -> (&'static str, &'static str) {
    shapes[level % shapes.len()]
}

/// Rewrite the brackets of a TeX formula by nesting level, and size them with
/// `\left`/`\right` only around tall content. Idempotent.
pub fn nest_tex(tex: &str) -> String {
    let mut parser = TexParser { s: tex, i: 0 };
    parser.sequence(None).0
}

struct TexParser<'a> {
    s: &'a str,
    i: usize,
}

enum TexToken {
    Open { floor: bool },
    Close { floor: bool },
    BraceOpen { script: bool },
    BraceClose,
    Other(String),
}

impl TexParser<'_> {
    fn rest(&self) -> &str {
        &self.s[self.i..]
    }
    fn eat(&mut self, prefix: &str) -> bool {
        if self.rest().starts_with(prefix) {
            self.i += prefix.len();
            true
        } else {
            false
        }
    }
    fn next(&mut self) -> Option<TexToken> {
        if self.i >= self.s.len() {
            return None;
        }
        for open in ["\\left(", "\\left\\{", "\\left[", "\\{", "(", "["] {
            if self.eat(open) {
                return Some(TexToken::Open { floor: false });
            }
        }
        for close in ["\\right)", "\\right\\}", "\\right]", "\\}", ")", "]"] {
            if self.eat(close) {
                return Some(TexToken::Close { floor: false });
            }
        }
        if self.eat("\\left\\lfloor") {
            return Some(TexToken::Open { floor: true });
        }
        if self.eat("\\right\\rfloor") {
            return Some(TexToken::Close { floor: true });
        }
        let script = self.s[..self.i].ends_with(['^', '_']);
        if self.eat("{") {
            return Some(TexToken::BraceOpen { script });
        }
        if self.eat("}") {
            return Some(TexToken::BraceClose);
        }
        let rest = self.rest();
        let length = if let Some(command) = rest.strip_prefix('\\') {
            let letters = command
                .find(|c: char| !c.is_ascii_alphabetic())
                .unwrap_or(command.len());
            // A control word, or a control symbol such as \, or \\.
            1 + if letters == 0 {
                command.chars().next().map_or(0, char::len_utf8)
            } else {
                letters
            }
        } else {
            rest.chars().next().map_or(1, char::len_utf8)
        };
        let token = rest[..length].to_string();
        self.i += length;
        Some(TexToken::Other(token))
    }
    /// Render up to the closing token `until`; return the text and the highest
    /// bracket level inside it (None when it contains no brackets).
    fn sequence(&mut self, until: Option<&str>) -> (String, Option<usize>) {
        let mut out = String::new();
        let mut level: Option<usize> = None;
        while let Some(token) = self.next() {
            match token {
                TexToken::Open { floor } => {
                    let (inner, inside) =
                        self.sequence(Some(if floor { "floor" } else { "bracket" }));
                    if floor {
                        out.push_str("\\left\\lfloor");
                        push_token(&mut out, &inner);
                        out.push_str("\\right\\rfloor");
                        level = level.max(inside);
                    } else {
                        let own = inside.map_or(0, |l| l + 1);
                        let (open, close) = shape(own, &SHAPES);
                        if TALL.iter().any(|t| inner.contains(t)) {
                            out.push_str(&format!("\\left{open}{inner}\\right{close}"));
                        } else {
                            out.push_str(&format!("{open}{inner}{close}"));
                        }
                        level = level.max(Some(own));
                    }
                }
                TexToken::Close { floor } => {
                    if until == Some(if floor { "floor" } else { "bracket" }) {
                        return (out, level);
                    }
                    // Unbalanced input is copied unchanged.
                    out.push_str(if floor { "\\right\\rfloor" } else { ")" });
                }
                TexToken::BraceOpen { script } => {
                    let (inner, inside) = self.sequence(Some("brace"));
                    out.push('{');
                    out.push_str(&inner);
                    out.push('}');
                    if !script {
                        level = level.max(inside);
                    }
                }
                TexToken::BraceClose => {
                    if until == Some("brace") {
                        return (out, level);
                    }
                    out.push('}');
                }
                TexToken::Other(text) => push_token(&mut out, &text),
            }
        }
        (out, level)
    }
}

/// Append `text`, separating it from a preceding control word such as
/// `\rfloor` when it starts with a letter.
fn push_token(out: &mut String, text: &str) {
    let word = out.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    if text.starts_with(|c: char| c.is_ascii_alphabetic())
        && word.len() < out.len()
        && word.ends_with('\\')
    {
        out.push(' ');
    }
    out.push_str(text);
}

/// The same convention for formulas written in running text, where `^( )`
/// and `_( )` only group a superscript or subscript and are kept as they are.
/// Signs such as `−-3` that come from inserting a negative number are tidied.
pub fn nest_text(text: &str) -> String {
    let text = tidy_signs(text);
    let chars: Vec<char> = text.chars().collect();
    // For each bracket: (index of open, index of close, is_group).
    let mut stack: Vec<(usize, bool, Option<usize>)> = vec![];
    let mut replace: Vec<(usize, usize, usize)> = vec![];
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '(' | '{' | '[' => {
                let group = c == '(' && i > 0 && matches!(chars[i - 1], '^' | '_');
                stack.push((i, group, None));
            }
            ')' | '}' | ']' => {
                let Some((open, group, inside)) = stack.pop() else {
                    continue;
                };
                let own = if group {
                    None
                } else {
                    let own = inside.map_or(0, |l| l + 1);
                    replace.push((open, i, own));
                    Some(own)
                };
                if let Some(parent) = stack.last_mut() {
                    if !parent.1 {
                        parent.2 = parent.2.max(own);
                    }
                }
            }
            _ => {}
        }
    }
    let mut out = chars.clone();
    for (open, close, level) in replace {
        let (o, c) = shape(level, &TEXT_SHAPES);
        out[open] = o.chars().next().unwrap_or('(');
        out[close] = c.chars().next().unwrap_or(')');
    }
    out.into_iter().collect()
}

/// A number as the base of a power in running text: 2, (-3) or (1/2).
pub fn text_base(value: &crate::math::Rational) -> String {
    if value.0.denom().is_one() && !value.0.is_negative() {
        value.to_string()
    } else {
        format!("({value})")
    }
}

/// `name` times a power, such as A·2^(n−1), A(-3)^(n−1) or a_2·(1/2)^(n−2);
/// a power with base 1 is left out.
pub fn text_times_power(name: &str, base: &crate::math::Rational, exponent: &str) -> String {
    if base.is_one() {
        return name.to_string();
    }
    let power = format!("{}^({exponent})", text_base(base));
    if power.starts_with('(') {
        format!("{name}{power}")
    } else {
        format!("{name}·{power}")
    }
}

/// A coefficient written before a factor: nothing for 1, - for −1.
pub fn text_coefficient(value: &crate::math::Rational) -> String {
    if value.is_one() {
        String::new()
    } else if *value == crate::math::Rational::integer(-1) {
        "-".into()
    } else {
        value.to_string()
    }
}

/// `−-3` → `+3`, `+-3` → `−3` after a negative number is inserted after a sign.
fn tidy_signs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if matches!(c, '+' | '−' | '-') && chars.peek() == Some(&'-') {
            chars.next();
            out.push(if c == '+' { '−' } else { '+' });
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tex_brackets_change_shape_from_the_inside() {
        assert_eq!(
            nest_tex("3\\,\\left(\\left(-2\\right)^{n-1}-\\left(-3\\right)^{n-1}\\right)"),
            "3\\,\\{(-2)^{n-1}-(-3)^{n-1}\\}"
        );
        assert_eq!(nest_tex("\\left(-2\\right)^{n-1}"), "(-2)^{n-1}");
        assert_eq!(
            nest_tex("\\left(\\left(n+1\\right)\\,\\left(\\left(n-1\\right)+1\\right)\\right)"),
            "[(n+1)\\,\\{(n-1)+1\\}]"
        );
        // Tall content keeps sized brackets.
        assert_eq!(
            nest_tex("\\left(\\left(\\frac{1}{2}\\right)^{n-1}-1\\right)"),
            "\\left\\{\\left(\\frac{1}{2}\\right)^{n-1}-1\\right\\}"
        );
        // A superscript is a separate level.
        assert_eq!(
            nest_tex("\\left(2^{\\left(n-1\\right)}+1\\right)"),
            "(2^{(n-1)}+1)"
        );
        // Floors are transparent.
        assert_eq!(
            nest_tex("\\left(\\left\\lfloor\\frac{n}{2}\\right\\rfloor+1\\right)"),
            "\\left(\\left\\lfloor\\frac{n}{2}\\right\\rfloor+1\\right)"
        );
        for tex in [
            "3\\,\\{(-2)^{n-1}-1\\}",
            "\\left\\{\\left(\\frac{1}{2}\\right)^{n-1}-1\\right\\}",
            "a_{n+1}=\\frac{\\{(n+1)^{2}\\}}{n}",
        ] {
            assert_eq!(nest_tex(&nest_tex(tex)), nest_tex(tex));
        }
    }

    #[test]
    fn text_brackets_follow_the_same_convention() {
        assert_eq!(
            nest_text("(A+B(n−1))r^(n−1)を代入する。"),
            "{A+B(n−1)}r^(n−1)を代入する。"
        );
        assert_eq!(nest_text("x_1^(2^(n−1))"), "x_1^(2^(n−1))");
        assert_eq!(nest_text("(2^(n−1)−1)/(2−1)"), "(2^(n−1)−1)/(2−1)");
        assert_eq!(nest_text("(λ−-3/2)(λ−1/2)=0"), "(λ+3/2)(λ−1/2)=0");
        assert_eq!(nest_text("(-1+-2(n−1))"), "{-1−2(n−1)}");
        assert_eq!(nest_text("((n+1)(n+2))"), "{(n+1)(n+2)}");
        assert_eq!(nest_text("({(n)})"), "[{(n)}]");
        use crate::math::Rational;
        assert_eq!(
            text_times_power("A", &Rational::integer(4), "n−1"),
            "A·4^(n−1)"
        );
        assert_eq!(
            text_times_power("A", &Rational::integer(-3), "n−1"),
            "A(-3)^(n−1)"
        );
        assert_eq!(
            text_times_power("A", &Rational::fraction(1, 2), "n−1"),
            "A(1/2)^(n−1)"
        );
        assert_eq!(text_times_power("A", &Rational::integer(1), "n−1"), "A");
    }
}
