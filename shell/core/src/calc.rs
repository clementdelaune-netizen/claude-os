//! Petite calculatrice pour la barre de recherche : « 12*8 », « (3+4)/2 », « 2,5 x 4 ».

/// Calcule l'expression, ou None si ce n'est pas un calcul (texte, nombre seul…).
pub fn eval(input: &str) -> Option<f64> {
    let s: String = input.trim().trim_end_matches('=').chars()
        .map(|c| match c { ',' => '.', 'x' | 'X' | '×' => '*', '÷' | ':' => '/', '−' => '-', _ => c })
        .filter(|c| !c.is_whitespace())
        .collect();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || "+-*/().%^".contains(c)) {
        return None;
    }
    // il faut au moins un opérateur entre deux nombres (sinon c'est juste un nombre)
    if !s.chars().skip(1).any(|c| "+-*/%^".contains(c)) {
        return None;
    }
    let mut p = Parser { s: s.as_bytes(), i: 0 };
    let v = p.expr()?;
    if p.i != p.s.len() || !v.is_finite() { return None; }
    Some(v)
}

/// Affichage du résultat à la française : « 96 », « 2,5 », « 0,333333 ».
pub fn format(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 && v.abs() < 1e15 {
        return format!("{}", v.round() as i64);
    }
    let t = format!("{:.6}", v);
    let t = t.trim_end_matches('0').trim_end_matches('.');
    t.replace('.', ",")
}

struct Parser<'a> { s: &'a [u8], i: usize }

impl Parser<'_> {
    fn peek(&self) -> Option<u8> { self.s.get(self.i).copied() }
    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        while let Some(c) = self.peek() {
            match c { b'+' => { self.i += 1; v += self.term()?; } b'-' => { self.i += 1; v -= self.term()?; } _ => break }
        }
        Some(v)
    }
    fn term(&mut self) -> Option<f64> {
        let mut v = self.power()?;
        while let Some(c) = self.peek() {
            match c {
                b'*' => { self.i += 1; v *= self.power()?; }
                b'/' => { self.i += 1; let d = self.power()?; if d == 0.0 { return None; } v /= d; }
                b'%' => { self.i += 1; v /= 100.0; }
                _ => break,
            }
        }
        Some(v)
    }
    fn power(&mut self) -> Option<f64> {
        let b = self.unary()?;
        if self.peek() == Some(b'^') { self.i += 1; let e = self.power()?; return Some(b.powf(e)); }
        Some(b)
    }
    fn unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(b'-') => { self.i += 1; Some(-self.unary()?) }
            Some(b'+') => { self.i += 1; self.unary() }
            _ => self.atom(),
        }
    }
    fn atom(&mut self) -> Option<f64> {
        if self.peek() == Some(b'(') {
            self.i += 1;
            let v = self.expr()?;
            if self.peek() != Some(b')') { return None; }
            self.i += 1;
            return Some(v);
        }
        let start = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == b'.') { self.i += 1; }
        std::str::from_utf8(&self.s[start..self.i]).ok()?.parse().ok()
    }
}

/// Adresse de recherche web pour un texte.
pub fn web_search_url(q: &str) -> String {
    let mut out = String::from("https://www.google.com/search?q=");
    for b in q.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calcule() {
        assert_eq!(eval("12*8"), Some(96.0));
        assert_eq!(eval("(3+4)/2"), Some(3.5));
        assert_eq!(eval("2,5 x 4"), Some(10.0));
        assert_eq!(eval("10 - 2 - 3"), Some(5.0));
        assert_eq!(eval("2^10"), Some(1024.0));
        assert_eq!(eval("-3+5"), Some(2.0));
        assert_eq!(eval("50%*200"), Some(100.0));
        assert_eq!(eval("7÷2="), Some(3.5));
    }
    #[test]
    fn pas_un_calcul() {
        assert_eq!(eval("chrome"), None);
        assert_eq!(eval("42"), None);
        assert_eq!(eval("-5"), None);
        assert_eq!(eval("1/0"), None);
        assert_eq!(eval("(1+2"), None);
        assert_eq!(eval(""), None);
    }
    #[test]
    fn affichage() {
        assert_eq!(format(96.0), "96");
        assert_eq!(format(2.5), "2,5");
        assert_eq!(format(1.0 / 3.0), "0,333333");
    }
    #[test]
    fn recherche_web() {
        assert_eq!(web_search_url("météo lyon"), "https://www.google.com/search?q=m%C3%A9t%C3%A9o+lyon");
        assert_eq!(web_search_url("a&b"), "https://www.google.com/search?q=a%26b");
    }
}
