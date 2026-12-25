//! Locate a literal Package.version without interpreting the rest of the package.
use anyhow::{Context, Result, bail, ensure};
use std::ops::Range;

pub(crate) fn version(content: &str) -> Result<(String, Range<usize>)> {
    let mut input = Cursor { rest: content };
    // Parentheses can enclose the constructor name or the entire manifest.
    let mut outer = input.open_parens();
    if input.take(".") {
        input.space();
    }
    ensure!(input.name()? == "Package", "expected a Package constructor");
    input.space();
    while outer > 0 && input.take(")") {
        outer -= 1;
        input.space();
    }
    ensure!(input.take("{"), "expected '{{' after Package");
    input.space();
    let mut version = None;
    while !input.take("}") {
        let field = input.name()?;
        input.space();
        ensure!(input.take(":"), "expected ':' after {field}");
        input.space();
        let newline = if field == "version" {
            ensure!(version.is_none(), "duplicate Package.version");
            let parens = input.open_parens();
            let literal = input.rest;
            let mut body = input
                .string()?
                .context("expected a quoted version string")?;
            if literal.starts_with("\"\"\"") {
                body = block_version(body)?;
            }
            ensure!(!body.is_empty(), "empty Package.version");
            let start = body.as_ptr() as usize - content.as_ptr() as usize;
            let text = if literal.starts_with('r') {
                body.to_owned()
            } else {
                decode_version(body)?
            };
            version = Some((text, start..start + body.len()));
            input.close_parens(parens)?;
            input.space()
        } else {
            input.skip_value()?
        };
        if input.take(",") {
            input.space();
        } else {
            ensure!(
                newline || input.rest.starts_with('}'),
                "expected comma, newline or '}}' after {field}"
            );
        }
    }
    input.close_parens(outer)?;
    input.space();
    ensure!(input.rest.is_empty(), "unexpected text after Package");
    version.context("missing Package.version")
}

struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.rest.strip_prefix(prefix) {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    // A newline, including the one after a comment, can separate fields.
    fn space(&mut self) -> bool {
        let before = self.rest;
        loop {
            self.rest = self
                .rest
                .trim_start_matches([' ', '\t', '\r', '\n', '\x0b', '\x0c']);
            if !self.take("//") {
                break;
            }
            self.rest = self.rest.trim_start_matches(|c| c != '\r' && c != '\n');
        }
        before[..before.len() - self.rest.len()].contains(['\r', '\n'])
    }

    fn open_parens(&mut self) -> usize {
        self.space();
        let mut count = 0;
        while self.take("(") {
            count += 1;
            self.space();
        }
        count
    }

    fn close_parens(&mut self, count: usize) -> Result<()> {
        for _ in 0..count {
            self.space();
            ensure!(self.take(")"), "expected ')'");
        }
        Ok(())
    }

    fn name(&mut self) -> Result<&'a str> {
        // Escaped identifiers such as r#version name the same field.
        self.take("r#");
        let before = self.rest;
        ensure!(
            before.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'),
            "expected an identifier in Package"
        );
        self.rest = before.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
        Ok(&before[..before.len() - self.rest.len()])
    }

    // Skip nested data iteratively. A separator ends the value only at depth zero.
    fn skip_value(&mut self) -> Result<bool> {
        let mut closing = Vec::new();
        loop {
            let ch = self
                .rest
                .chars()
                .next()
                .context("incomplete Package field")?;
            match ch {
                '"' | 'r' if self.string()?.is_some() => (),
                'a'..='z' | 'A'..='Z' | '_' | '.' => {
                    if self.take(".") {
                        self.space();
                    }
                    self.name()?;
                }
                _ => {
                    match ch {
                        '(' => closing.push(')'),
                        '[' => closing.push(']'),
                        '{' => closing.push('}'),
                        ')' | ']' | '}' => ensure!(closing.pop() == Some(ch), "unexpected '{ch}'"),
                        ',' | ':' if !closing.is_empty() => (),
                        '0'..='9' => (),
                        _ => bail!("unexpected '{ch}' in Package field"),
                    }
                    self.rest = &self.rest[1..];
                }
            }
            let newline = self.space();
            if closing.is_empty() && (newline || self.rest.starts_with([',', '}'])) {
                return Ok(newline);
            }
        }
    }

    // Return a slice of the original source, not a normalized or re-quoted value.
    fn string(&mut self) -> Result<Option<&'a str>> {
        if let Some(after_r) = self.rest.strip_prefix('r') {
            let quote = after_r.trim_start_matches('#');
            if let Some(body) = quote.strip_prefix('"') {
                let hashes = &after_r[..after_r.len() - quote.len()];
                let (value, rest) = body
                    .split_once(&format!("\"{hashes}"))
                    .context("unterminated raw string")?;
                self.rest = rest;
                return Ok(Some(value));
            }
        }
        if !self.take("\"") {
            return Ok(None);
        }
        let block = self.take("\"\"");
        let delimiter = if block { "\"\"\"" } else { "\"" };
        let start = self.rest;
        loop {
            let next = self
                .rest
                .find(['"', '\\', '$'])
                .context("unterminated string")?;
            self.rest = &self.rest[next..];
            if self.rest.starts_with(delimiter) {
                let body = &start[..start.len() - self.rest.len()];
                self.rest = &self.rest[delimiter.len()..];
                return Ok(Some(body));
            }
            if self.take("\\") {
                let escaped = self.rest.chars().next().context("unfinished escape")?;
                self.rest = &self.rest[escaped.len_utf8()..];
            } else if self.take("$") {
                if !self.take("$") {
                    ensure!(
                        !self
                            .rest
                            .starts_with(|c: char| c == '{' || c == '_' || c.is_ascii_alphabetic()),
                        "string interpolation is not supported"
                    );
                }
            } else {
                self.take("\"");
            }
        }
    }
}

// Blood strips the line breaks and the closing delimiter's indentation.
fn block_version(body: &str) -> Result<&str> {
    let body = body.trim_start_matches([' ', '\t']);
    let body = body
        .strip_prefix("\r\n")
        .or_else(|| body.strip_prefix(['\r', '\n']))
        .context("expected a newline after the block string opener")?;
    let line = body.trim_end_matches([' ', '\t']);
    let indent = &body[line.len()..];
    let line = line
        .strip_suffix("\r\n")
        .or_else(|| line.strip_suffix(['\r', '\n']))
        .context("block string closer must start a line")?;
    line.strip_prefix(indent)
        .context("block string indentation does not match its closer")
}

// Only hexadecimal and Unicode escapes can encode a digit or a dot.
fn decode_version(mut body: &str) -> Result<String> {
    let mut text = String::new();
    while let Some((prefix, escape)) = body.split_once('\\') {
        text.push_str(prefix);
        let (digits, rest) = if let Some(hex) = escape.strip_prefix('x') {
            hex.split_at_checked(2)
                .context("expected two hexadecimal digits")?
        } else if let Some(unicode) = escape.strip_prefix("u{") {
            let (digits, rest) = unicode
                .split_once('}')
                .context("unfinished Unicode escape")?;
            (digits.strip_prefix('+').unwrap_or(digits), rest)
        } else {
            bail!("unsupported escape in version string");
        };
        ensure!(
            digits.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid hexadecimal escape"
        );
        let byte = u8::from_str_radix(digits, 16).context("expected an ASCII version character")?;
        text.push(char::from(byte));
        body = rest;
    }
    text.push_str(body);
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn locates_the_original_version_inside_literal_delimiters() {
        for (before, body, after) in [
            ("\"", "1.2.3", "\""),
            ("(( r\"", "1.2.3", "\" ))"),
            ("r###\"", "1.2.3", "\"###"),
            ("\"", r"\x31\u{2e}2.\u{+33}", "\""),
            ("\"\"\"\n    ", "1.2.3", "\n    \"\"\""),
            ("\"\"\" \r\n\t", r"1.2.\x33", "\r\n\t\"\"\""),
        ] {
            let manifest = format!(
                "/// 版本\n(.Package {{ name: \"demo\", r#version // note\n: {before}{body}{after}, }})"
            );
            let (text, range) = version(&manifest).unwrap();
            assert_eq!(text, "1.2.3");
            assert_eq!(&manifest[range], body);
        }
    }

    #[test]
    fn ignores_separators_and_field_names_in_other_values() {
        let manifest = r####"Package {
    name: "demo" // version: "9.0.0"
    trust: .User
    ffi: Ffi { symbols: [r##" } " version: "1.2.3" // "# ] "##, "escaped \" }"] }
    deps: [Dep { name: "dep", source: .Git { version: "9.0.0" } }]
    version: "1.2.3"
    src: """
        version: "1.2.3" }
        """
}"####;
        let (text, range) = version(manifest).unwrap();
        assert_eq!(text, "1.2.3");
        assert!(manifest[..range.start].ends_with("\n    version: \""));
    }

    #[test]
    fn rejects_ambiguous_or_incomplete_input() {
        for manifest in [
            r#"Workspace { version: "1.2.3" }"#,
            r#"Package { version: "1.2.3" } Package {}"#,
            r#"Package { version: "1.2.3", r#version: "1.2.3" }"#,
            r#"Package { version: "1.2.3" name: "demo" }"#,
            r#"Package { name: "demo" version: "1.2.3" }"#,
            r#"Package { version: ("1.2.3",) }"#,
            r#"Package { version: "\x+1.2.3" }"#,
            r#"Package { version: "\u{31.2.3" }"#,
            r#"Package { version: "\x中" }"#,
            r#"Package { version: "1.2.3", deps: [Dep {} }"#,
            r#"Package { version: "1.2.3", src: r##"open" }"#,
            r#"Package { version: "1.2.3", src: """open" }"#,
            "Package { version: \"\"\"\n1.2.3\n    \"\"\" }",
            "Package { version: \"\"\"\n\"\"\" }",
            "Package { version: \"1.2.3\" // }",
        ] {
            assert!(version(manifest).is_err(), "accepted {manifest}");
        }
    }
}
