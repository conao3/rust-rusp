use anyhow::Context;

use crate::types;

static INT_PATTERN: once_cell::sync::Lazy<regex::Regex> =
    once_cell::sync::Lazy::new(|| regex::Regex::new(r"^[+-]?[0-9]+$").unwrap());
static FLOAT_PATTERN: once_cell::sync::Lazy<regex::Regex> =
    once_cell::sync::Lazy::new(|| regex::Regex::new(r"^[+-]?[0-9]*\.[0-9]+$").unwrap());

pub struct Reader<'a> {
    input: &'a str,
}

impl<'a> Reader<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input }
    }

    fn skip_layout(&mut self) {
        loop {
            self.input = self.input.trim_start();
            if !self.input.starts_with(';') {
                return;
            }
            self.input = self.input.split_once('\n').map_or("", |(_, rest)| rest);
        }
    }

    fn token(&self) -> &'a str {
        let end = self
            .input
            .find(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ';'))
            .unwrap_or(self.input.len());
        &self.input[..end]
    }

    fn take_token(&mut self) -> &'a str {
        let token = self.token();
        self.input = &self.input[token.len()..];
        token
    }

    fn read_string(&mut self) -> anyhow::Result<types::RuspExp> {
        let mut result = String::new();
        let mut chars = self.input.chars();

        chars.next(); // skip first "
        loop {
            let c = chars.next();
            match c {
                Some('"') => {
                    break;
                }
                Some('\\') => match chars.next() {
                    Some('\"') => result.push('"'),
                    Some('\\') => result.push('\\'),
                    Some(s) => {
                        return Err(anyhow::anyhow!(types::RuspErr::ReaderInvalidEscapeError {
                            char: s
                        }))
                    }
                    None => return Err(anyhow::anyhow!(types::RuspErr::ReaderUnclosedStringError)),
                },
                Some(c) => {
                    result.push(c);
                }
                None => anyhow::bail!(types::RuspErr::ReaderUnclosedStringError),
            }
        }
        self.input = chars.as_str();
        Ok(types::RuspExp::Atom(types::RuspAtom::String(result)))
    }

    fn read_atom(&mut self) -> anyhow::Result<types::RuspExp> {
        let token = self.take_token();
        let atom = if FLOAT_PATTERN.is_match(token) {
            types::RuspAtom::Float(token.parse().context("Invalid floating-point literal")?)
        } else if INT_PATTERN.is_match(token) {
            types::RuspAtom::Int(
                token
                    .parse()
                    .context("Integer literal is outside the i64 range")?,
            )
        } else {
            types::RuspAtom::Symbol(token.to_owned())
        };
        Ok(types::RuspExp::Atom(atom))
    }

    fn read_cons(&mut self) -> anyhow::Result<types::RuspExp> {
        let mut items = Vec::new();
        let tail = loop {
            self.skip_layout();
            anyhow::ensure!(!self.input.is_empty(), types::RuspErr::ReaderEofError);

            if self.input.starts_with(')') {
                self.input = &self.input[1..];
                break types::nil!();
            }
            if self.input.starts_with('.') && self.token() == "." {
                anyhow::ensure!(!items.is_empty(), types::RuspErr::ReaderError);
                self.input = &self.input[1..];
                self.skip_layout();
                anyhow::ensure!(self.token() != ".", types::RuspErr::ReaderError);
                let tail = self.read()?;
                self.skip_layout();
                anyhow::ensure!(!self.input.is_empty(), types::RuspErr::ReaderEofError);
                anyhow::ensure!(self.input.starts_with(')'), types::RuspErr::ReaderError);
                self.input = &self.input[1..];
                break tail;
            }
            items.push(self.read()?);
        };

        Ok(items
            .into_iter()
            .rev()
            .fold(tail, |cdr, car| types::RuspExp::Cons {
                car: Box::new(car),
                cdr: Box::new(cdr),
            }))
    }

    /// Read the next form, or return [None] at a clean end of input.
    ///
    /// An unfinished form still returns an error.
    pub fn read_next(&mut self) -> anyhow::Result<Option<types::RuspExp>> {
        self.skip_layout();
        if self.input.is_empty() {
            return Ok(None);
        }
        self.read_form().map(Some)
    }

    /// Read one form, returning a reader EOF error if no form is present.
    pub fn read(&mut self) -> anyhow::Result<types::RuspExp> {
        self.read_next()?
            .ok_or_else(|| types::RuspErr::ReaderEofError.into())
    }

    fn read_form(&mut self) -> anyhow::Result<types::RuspExp> {
        let c = self
            .input
            .chars()
            .next()
            .ok_or(types::RuspErr::ReaderEofError)?;

        match c {
            '\'' => {
                self.input = &self.input[1..]; // skip '\''
                Ok(types::RuspExp::Cons {
                    car: Box::new(types::RuspExp::Atom(types::RuspAtom::Symbol(
                        "quote".to_string(),
                    ))),
                    cdr: Box::new(types::RuspExp::Cons {
                        car: Box::new(self.read()?),
                        cdr: Box::new(types::nil!()),
                    }),
                })
            }
            ':' => {
                self.input = &self.input[1..];
                Ok(types::RuspExp::Atom(types::RuspAtom::Keyword(
                    self.take_token().to_owned(),
                )))
            }
            '\"' => self.read_string(),
            '(' => {
                self.input = &self.input[1..]; // skip '('
                self.read_cons()
            }
            ')' => {
                self.input = &self.input[1..]; // skip ')'
                Err(anyhow::anyhow!(types::RuspErr::ReaderError))
            }
            _ => self.read_atom(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use types::RuspAtom::*;
    use types::RuspErr;
    use types::RuspExp::*;

    #[test]
    fn test_read_atom() {
        let input = "";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuspErr::ReaderEofError.to_string());

        let input = "   ";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuspErr::ReaderEofError.to_string());

        let input = "42";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Int(42)));

        let input = "42.3";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Float(42.3)));

        let input = "   42.3";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Float(42.3)));

        let input = "a";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Symbol('a'.to_string())));

        let input = "   a";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Symbol('a'.to_string())));

        let input = "1+";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, Atom(Symbol("1+".to_string())));
    }

    #[test]
    fn test_read_cons() {
        let input = "()";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(exp, types::nil!());

        let input = "(1 2 3)";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(
            exp,
            Cons {
                car: Box::new(Atom(Int(1))),
                cdr: Box::new(Cons {
                    car: Box::new(Atom(Int(2))),
                    cdr: Box::new(Cons {
                        car: Box::new(Atom(Int(3))),
                        cdr: Box::new(types::nil!()),
                    }),
                }),
            }
        );

        let input = "(1 2 . 3)";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap();
        assert_eq!(
            exp,
            Cons {
                car: Box::new(Atom(Int(1))),
                cdr: Box::new(Cons {
                    car: Box::new(Atom(Int(2))),
                    cdr: Box::new(Atom(Int(3))),
                }),
            }
        );

        let input = "(1 2 . 3";
        let mut reader = Reader::new(input);
        let exp = reader.read().unwrap_err();
        assert_eq!(exp.to_string(), RuspErr::ReaderEofError.to_string());
    }
}
