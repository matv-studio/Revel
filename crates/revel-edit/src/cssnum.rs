//! Valeur CSS d'une longueur calculée en pixels pour une largeur d'écran (tailles des styles de
//! texte, D-218) : nombres en `px`, `rem`/`em` (16 px), `vw`, `clamp()`, `min()`, `max()`,
//! `calc()`, `var(--x)` (lu par `var`). Autre forme (`%`, `vh`, mot-clé) : `None`.

/// Pixels de `value` pour une fenêtre large de `width` ; `var` donne la valeur d'une variable.
pub fn px(value: &str, width: f64, var: &dyn Fn(&str) -> Option<String>) -> Option<f64> {
    let mut p = Parser {
        s: value.trim().as_bytes(),
        i: 0,
        width,
        var,
        depth: 0,
    };
    let v = p.sum()?;
    p.ws();
    (p.i == p.s.len() && v.is_finite()).then_some(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    width: f64,
    var: &'a dyn Fn(&str) -> Option<String>,
    depth: u32,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.get(self.i) == Some(&c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        loop {
            self.ws();
            match self.s.get(self.i) {
                Some(b'+') => {
                    self.i += 1;
                    v += self.term()?;
                }
                // `-` d'une soustraction (entouré d'espaces dans `calc`) ; `-2px` reste un nombre.
                Some(b'-') if self.s.get(self.i + 1).is_some_and(u8::is_ascii_whitespace) => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        loop {
            if self.eat(b'*') {
                v *= self.factor()?;
            } else if self.eat(b'/') {
                let d = self.factor()?;
                if d == 0.0 {
                    return None;
                }
                v /= d;
            } else {
                return Some(v);
            }
        }
    }

    fn args(&mut self) -> Option<Vec<f64>> {
        let mut out = vec![self.sum()?];
        while self.eat(b',') {
            out.push(self.sum()?);
        }
        self.eat(b')').then_some(out)
    }

    fn factor(&mut self) -> Option<f64> {
        self.ws();
        if self.eat(b'(') {
            let v = self.sum()?;
            return self.eat(b')').then_some(v);
        }
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphabetic() || self.s[self.i] == b'-' && self.i == start)
        {
            self.i += 1;
        }
        let word = std::str::from_utf8(&self.s[start..self.i])
            .ok()?
            .to_ascii_lowercase();
        if !word.is_empty() && word != "-" {
            if !self.eat(b'(') {
                return None;
            }
            return match word.as_str() {
                "calc" => {
                    let v = self.sum()?;
                    self.eat(b')').then_some(v)
                }
                "min" => self.args()?.into_iter().reduce(f64::min),
                "max" => self.args()?.into_iter().reduce(f64::max),
                "clamp" => match self.args()?.as_slice() {
                    [lo, v, hi] => Some(v.min(*hi).max(*lo)),
                    _ => None,
                },
                "var" => self.var_ref(),
                _ => None,
            };
        }
        self.i = start;
        self.number()
    }

    /// `var(--x)` ou `var(--x, repli)`.
    fn var_ref(&mut self) -> Option<f64> {
        self.ws();
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphanumeric() || matches!(self.s[self.i], b'-' | b'_'))
        {
            self.i += 1;
        }
        let name = std::str::from_utf8(&self.s[start..self.i])
            .ok()?
            .to_string();
        let got = if self.depth < 8 {
            (self.var)(&name).and_then(|v| {
                let mut p = Parser {
                    s: v.trim().as_bytes(),
                    i: 0,
                    width: self.width,
                    var: self.var,
                    depth: self.depth + 1,
                };
                let r = p.sum()?;
                p.ws();
                (p.i == p.s.len()).then_some(r)
            })
        } else {
            None
        };
        let fallback = if self.eat(b',') {
            Some(self.sum()?)
        } else {
            None
        };
        if !self.eat(b')') {
            return None;
        }
        got.or(fallback)
    }

    fn number(&mut self) -> Option<f64> {
        self.ws();
        let start = self.i;
        if matches!(self.s.get(self.i), Some(b'-' | b'+')) {
            self.i += 1;
        }
        while self.i < self.s.len() && (self.s[self.i].is_ascii_digit() || self.s[self.i] == b'.') {
            self.i += 1;
        }
        let n: f64 = std::str::from_utf8(&self.s[start..self.i])
            .ok()?
            .parse()
            .ok()?;
        let u0 = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_alphabetic() {
            self.i += 1;
        }
        let unit = std::str::from_utf8(&self.s[u0..self.i])
            .ok()?
            .to_ascii_lowercase();
        Some(match unit.as_str() {
            "" | "px" => n,
            "rem" | "em" => n * 16.0,
            "vw" => n * self.width / 100.0,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longueurs_calculees() {
        let none = |_: &str| None;
        let vars = |n: &str| match n {
            "--text-72" => Some("clamp(48px, 5vw, 72px)".to_string()),
            "--base" => Some("1rem".to_string()),
            _ => None,
        };
        assert_eq!(px("20px", 1280.0, &none), Some(20.0));
        assert_eq!(px("1.5rem", 1280.0, &none), Some(24.0));
        assert_eq!(px("clamp(32px, 4vw, 64px)", 1280.0, &none), Some(51.2));
        assert_eq!(px("clamp(32px, 4vw, 64px)", 767.0, &none), Some(32.0));
        assert_eq!(px("var(--text-72)", 1600.0, &vars), Some(72.0));
        assert_eq!(px("calc(var(--base) * 2 + 4px)", 1280.0, &vars), Some(36.0));
        assert_eq!(px("calc(100vw - 40px)", 1000.0, &none), Some(960.0));
        assert_eq!(px("min(10vw, 50px)", 400.0, &none), Some(40.0));
        assert_eq!(px("var(--nope, 12px)", 1280.0, &vars), Some(12.0));
        assert_eq!(px("50%", 1280.0, &none), None);
        assert_eq!(px("large", 1280.0, &none), None);
        assert_eq!(px("var(--nope)", 1280.0, &vars), None);
    }
}
