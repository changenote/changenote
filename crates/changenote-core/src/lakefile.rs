use anyhow::{Context, Result, bail, ensure};
use std::ops::Range;
use std::str::Chars;

pub(crate) fn version_span(source: &str) -> Result<Range<usize>> {
    let tokens = tokenize(source)?;
    let mut packages = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| token.depth == 0 && token.text == "package");
    let (start, package) = packages
        .next()
        .context("missing top-level package declaration")?;
    ensure!(packages.next().is_none(), "duplicate package declaration");
    ensure!(
        package.column == 0 && !conditional_package(&tokens[..start]),
        "expected an unconditional, unindented package declaration"
    );

    let mut body = &tokens[start + 1..];
    if let [name, rest @ ..] = body
        && !matches!(name.text, "where" | "{")
    {
        body = rest;
    }
    let (header, body) = body
        .split_first()
        .context("missing package configuration")?;
    let fields: Vec<_> = match header.text {
        "where" => body
            .iter()
            .filter(|t| t.depth == 0)
            .take_while(|t| !t.starts_command() && t.text != "where")
            .collect(),
        "{" => body
            .iter()
            .filter(|t| t.depth == 1)
            .take_while(|t| t.text != "}")
            .collect(),
        _ => bail!("expected a package configuration with 'where' or braces"),
    };
    // A trailing `where` starts local definitions only after the closing brace.
    ensure!(
        !fields.iter().any(|t| t.text == "where"),
        "ambiguous 'where' in package fields"
    );
    let indent = fields.first().context("missing package version")?.column;
    ensure!(
        (header.text == "{" || indent > 0) && fields.iter().all(|t| t.column >= indent),
        "ambiguous package field indentation"
    );
    let mut span = None;
    // Lake separates fields by a semicolon or a return to the first field's column.
    for field in fields.chunk_by(|prev, next| prev.text != ";" && next.column != indent) {
        let [key, assign, value, tail @ ..] = field else {
            bail!("expected a package field assignment");
        };
        ensure!(assign.text == ":=", "expected ':=' after {}", key.text);
        if !key.is_version() {
            ensure!(
                !field
                    .windows(2)
                    .any(|w| w[0].is_version() && w[1].text == ":="),
                "ambiguous package version assignment"
            );
            continue;
        }
        ensure!(span.is_none(), "duplicate package version");
        ensure!(
            value.text.starts_with("v!\"")
                && value.text.ends_with('"')
                && (tail.is_empty() || (tail.len() == 1 && tail[0].text == ";")),
            "computed package versions are not supported"
        );
        span = Some(value.start + 3..value.start + value.text.len() - 1);
    }
    span.context("missing package version")
}

fn conditional_package(prefix: &[Token<'_>]) -> bool {
    if !prefix
        .windows(2)
        .any(|w| w[0].depth == 0 && w[0].text == "meta" && w[1].text == "if")
    {
        return false;
    }
    // A Lake `then do` block at column zero extends to its matching `else`.
    // Nested conditionals must not close the outer block.
    let mut guards = 0;
    for (i, token) in prefix.iter().enumerate().filter(|(_, t)| t.depth == 0) {
        if guards > 0 {
            match token.text {
                "if" => guards += 1,
                "else" => guards -= 1,
                _ => (),
            }
        }
        if guards == 0
            && matches!(token.text, "then" | "else")
            && let [next, first, ..] = &prefix[i + 1..]
            && next.text == "do"
            && first.column == 0
        {
            guards = 1;
        }
    }
    if guards > 0 {
        return true;
    }
    // Walk back through attributes and scoped commands such as `open Lean in`.
    let mut top = prefix.iter().rev().filter(|t| t.depth == 0).peekable();
    while let Some(token) = top.next() {
        match token.text {
            "then" | "else" | "do" => return true,
            "[" if top.next_if(|t| t.text == "@").is_some() => (),
            text if text.starts_with("/--") => (),
            "in" => {
                while let Some(t) =
                    top.next_if(|t| !matches!(t.text, "then" | "else" | "do" | "in"))
                {
                    if t.column == 0 {
                        break;
                    }
                }
            }
            _ => break,
        }
    }
    false
}

struct Token<'a> {
    text: &'a str,
    start: usize,
    column: usize,
    depth: usize,
}

impl Token<'_> {
    fn is_version(&self) -> bool {
        matches!(self.text, "version" | "«version»")
    }

    // A dedented operator or version assignment is not a new command.
    fn starts_command(&self) -> bool {
        self.column == 0
            && !self.is_version()
            && (self.text.starts_with("/-")
                || self
                    .text
                    .starts_with(|c: char| c.is_alphabetic() || matches!(c, '@' | '#')))
    }
}

// Track layout and delimiters without evaluating the Lake configuration.
fn tokenize(source: &str) -> Result<Vec<Token<'_>>> {
    let mut tokens = Vec::new();
    let mut chars = source.chars();
    let mut closing = Vec::new();
    let mut column = 0;
    while let Some(c) = chars.next() {
        let start = source.len() - chars.as_str().len() - c.len_utf8();
        let depth = closing.len();
        let mut trivia = false;
        match c {
            c if c.is_whitespace() => trivia = true,
            '-' if take(&mut chars, '-') => {
                chars.find(|&c| c == '\n');
                trivia = true;
            }
            '/' if take(&mut chars, '-') => {
                // Lean uses the start of a documentation comment for command indentation.
                trivia = !chars.as_str().starts_with(['-', '!']);
                let mut level = 1;
                while level > 0 {
                    match chars.next().context("unterminated block comment")? {
                        '/' if take(&mut chars, '-') => level += 1,
                        '-' if take(&mut chars, '/') => level -= 1,
                        _ => (),
                    }
                }
            }
            'r' if chars.as_str().trim_start_matches('#').starts_with('"') => {
                let (hashes, body) = chars.as_str().split_once('"').unwrap();
                let (_, rest) = body
                    .split_once(&format!("\"{hashes}"))
                    .context("unterminated raw string")?;
                chars = rest.chars();
            }
            '`' => chars = after_name(chars.as_str())?,
            '\'' if take(&mut chars, '\'') => (),
            '\'' => character(&mut chars)?,
            '"' => string(&mut chars, false, &mut closing)?,
            '(' => closing.push(')'),
            '[' => closing.push(']'),
            '{' => closing.push('}'),
            '⟨' => closing.push('⟩'),
            '}' if closing.last() == Some(&'"') => {
                closing.pop();
                string(&mut chars, true, &mut closing)?;
            }
            ')' | ']' | '}' | '⟩' => {
                ensure!(closing.pop() == Some(c), "unexpected '{c}'");
                if c == ']' {
                    // In xs[i]'proof the apostrophe is part of the indexing operator.
                    take(&mut chars, '\'');
                }
            }
            ':' => {
                take(&mut chars, '=');
            }
            c if c.is_alphanumeric() || matches!(c, '_' | '«') => {
                chars = after_name(&source[start..])?;
                if take(&mut chars, '!') && take(&mut chars, '"') {
                    string(&mut chars, true, &mut closing)?;
                }
            }
            _ => (),
        }
        let text = &source[start..source.len() - chars.as_str().len()];
        if !trivia && depth <= 1 {
            tokens.push(Token {
                text,
                start,
                column,
                depth,
            });
        }
        column = match text.rsplit_once('\n') {
            Some((_, line)) => line.chars().count(),
            None => column + text.chars().count(),
        };
    }
    ensure!(closing.is_empty(), "unclosed delimiter");
    Ok(tokens)
}

fn after_name(mut text: &str) -> Result<Chars<'_>> {
    loop {
        text = text.trim_start_matches(|c: char| {
            c.is_alphanumeric() || matches!(c, '_' | '\'' | '.' | '?')
        });
        if !text.starts_with('«') {
            return Ok(text.chars());
        }
        (_, text) = text
            .split_once('»')
            .context("unterminated quoted identifier")?;
    }
}

fn take(chars: &mut Chars<'_>, c: char) -> bool {
    if chars.as_str().starts_with(c) {
        chars.next();
        true
    } else {
        false
    }
}

fn character(chars: &mut Chars<'_>) -> Result<()> {
    if chars.next().context("missing character")? == '\\' {
        let digits = match chars.next() {
            Some('x') => 2,
            Some('u') => 4,
            Some('\\' | '"' | '\'' | 'r' | 'n' | 't') => 0,
            _ => bail!("invalid character escape"),
        };
        ensure!(
            (0..digits).all(|_| chars.next().is_some_and(|c| c.is_ascii_hexdigit())),
            "invalid character escape"
        );
    }
    ensure!(take(chars, '\''), "invalid character literal");
    Ok(())
}

fn string(chars: &mut Chars<'_>, interpolated: bool, closing: &mut Vec<char>) -> Result<()> {
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '{' if interpolated => {
                // Resume the string after the embedded Lean term's closing brace.
                closing.push('"');
                return Ok(());
            }
            '"' => return Ok(()),
            _ => (),
        }
    }
    bail!("unterminated string literal")
}

#[cfg(test)]
mod tests {
    use super::version_span;

    #[test]
    fn finds_only_the_direct_package_field() {
        let source = r###"import Lake
open Lake DSL
/- /- nested -/
package commented where version := v!"0.0.1"
-/
def raw := r##"
package inString where version := v!"0.0.2"
"##
def quoted := '\"'
def characters := ['x', '\'', '\x2f', '\u03bb', '測']
def key := `package
def sample := s!"{if true then "hello" else "bye"}
package example where version := v!\"0.0.3\""
require other from git "https://example.org/other" @ "1.2.3"

package «測試-pkg» where
  -- version := v!"0.0.4"
  description := "version := v!\"0.0.5\""
  versionTags := #["v1.2.3"]
  leanOptions := #[⟨`autoImplicit, false⟩]
  version /- release -/ :=
    v!"1.2.3" -- keep
  keywords := #["1.2.3"]

/-- Ignore this unrelated version. -/
def other := { version := v!"0.0.6" }
"###;
        let span = version_span(source).unwrap();
        assert_eq!(&source[span.clone()], "1.2.3");
        assert!(source[..span.start].ends_with("\n    v!\""));
    }

    #[test]
    fn handles_lake_package_layouts() {
        for source in [
            "open Lake DSL in\npackage pkg where version := v!\"1.2.3\"",
            "package pkg where\n  description := toString `where\n  homepage := xs[0]'h\n  version := v!\"1.2.3\"",
            "meta if false then\n  #check Nat\nopen Lean in\npackage pkg where\n  version := v!\"1.2.3\"",
            "meta if false then do\n#check Nat\nelse #check Int\npackage pkg where version := v!\"1.2.3\"",
            r#"package "a-b" where version := v!"1.2.3""#,
            r#"package Acme.«my-pkg» where version := v!"1.2.3""#,
            r#"package «my-org».Pkg where version := v!"1.2.3""#,
            r#"package «a-b» { description := "pkg"; version := v!"1.2.3" }"#,
            r#"package pkg where «version» := v!"1.2.3"; testDriver := "test""#,
            "package pkg {\n  version := v!\"1.2.3\"\n  keywords := #[\"math\"]\n}",
        ] {
            assert_eq!(&source[version_span(source).unwrap()], "1.2.3");
        }
    }

    #[test]
    fn rejects_ambiguous_or_nonliteral_versions() {
        for source in [
            "package pkg\nlean_lib Other where\n  version := v!\"1.2.3\"",
            "package pkg where\n  description := { version := v!\"1.2.3\" }",
            "package pkg where\n  -- version := v!\"1.2.3\"",
            "package pkg where\n  versionTags := #[\"v1.2.3\"]",
            "package pkg where\n  version := v!\"{major}.2.3\"",
            "package pkg where\n  version := v!\"1.2.3\"\n|> fun (_ : StdVer) => v!\"2.0.0\"",
            "package pkg where\n  version := v!\"1.2.3\"\n  «version» := v!\"1.2.4\"",
            "package pkg where\n  version := v!\"1.2.3\"\n  description := \"pkg\"\n    «version» := v!\"2.0.0\"",
            "package pkg where\n  version := v!\"1.2.3\"\nversion := v!\"2.0.0\"",
            "package pkg {\n  version := v!\"1.2.3\"\n  description := \"pkg\" where\n  other := \"value\"\n}",
            "package pkg { version := v!\"1.2.3\"; version := v!\"1.2.4\" }",
            "package a where version := v!\"1.2.3\"\npackage b",
            "meta if true then\npackage dev where version := v!\"1.2.3\"",
            "meta if false then\n/-- Package. -/\npackage dev where version := v!\"1.2.3\"",
            "package pkg where\n  version := v!\"1.2.3\"\n  description := 'abc'",
            "meta if false then do\npackage dev where version := v!\"1.2.3\"",
            "meta if false then do\nmeta if true then #check Nat else #check Int\npackage dev where version := v!\"1.2.3\"",
            "meta if false then\nopen Lean in\npackage dev where version := v!\"1.2.3\"",
            "meta if false then\nset_option autoImplicit false in\nopen Lean in\npackage dev where version := v!\"1.2.3\"",
            "meta if false then\npackage dev where version := v!\"1.2.3\"\nelse package prod where version := v!\"4.5.6\"",
            "package pkg where\n  description := toString (version : StdVer) where\n  version := v!\"1.2.3\"",
            "package pkg where\n    description := \"pkg\"\n  def other : PackageConfig `a `a where\n    version := v!\"1.2.3\"",
            "package pkg where version := v!\"1.2.3\" /-",
            "package pkg where version := v!\"1.2.3",
            "package pkg { version := v!\"1.2.3\"",
            "def x := `(command|\npackage pkg where\n  version := v!\"1.2.3\")",
        ] {
            assert!(version_span(source).is_err(), "accepted {source}");
        }
    }
}
