//! A deliberately small .env dialect. No shell, interpolation or access to the
//! parent environment. Diagnostics must never include the offending value.
use std::collections::BTreeMap;
use zeroize::Zeroizing;

pub(crate) type Values = BTreeMap<String, Zeroizing<String>>;

pub(crate) fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with(|c: char| c.is_ascii_digit())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub(crate) fn parse(input: &str) -> Result<Values, String> {
    let mut rows = input.trim_start_matches('\u{feff}').lines().enumerate();
    let mut values = Values::new();
    while let Some((i, line)) = rows.next() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || format!("Linha {} inválida. Use NOME=valor literal.", i + 1);
        let line = line.strip_prefix("export ").unwrap_or(line).trim_start();
        let (name, raw) = line.split_once('=').ok_or_else(invalid)?;
        let name = name.trim_end();
        if !valid_name(name) {
            return Err(invalid());
        }
        if values.contains_key(name) {
            return Err(format!("Variável repetida na linha {}.", i + 1));
        }
        let space_before_value = raw.starts_with(char::is_whitespace);
        let raw = raw.trim_start();
        let mut out = Zeroizing::new(String::new());
        if let Some(quote @ ('\'' | '"')) = raw.chars().next() {
            let mut rest = &raw[1..];
            'quoted: loop {
                let mut chars = rest.chars();
                while let Some(c) = chars.next() {
                    if c == quote {
                        let suffix = chars.as_str().trim_start();
                        if !suffix.is_empty() && !suffix.starts_with('#') {
                            return Err(invalid());
                        }
                        break 'quoted;
                    }
                    if quote == '"' && c == '\\' {
                        let escaped = match chars.next().ok_or_else(invalid)? {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            x @ ('"' | '\\' | '$') => x,
                            _ => return Err(invalid()),
                        };
                        out.push(escaped);
                    } else if quote == '"' && c == '$' && expands(chars.as_str()) {
                        return Err(invalid());
                    } else {
                        out.push(c);
                    }
                }
                out.push('\n');
                rest = rows.next().ok_or_else(invalid)?.1;
            }
        } else {
            let mut previous_space = space_before_value;
            for (index, c) in raw.char_indices() {
                if c == '#' && previous_space {
                    break;
                }
                if c == '$' && expands(&raw[index + 1..]) {
                    return Err(invalid());
                }
                out.push(c);
                previous_space = c.is_whitespace();
            }
            let len = out.trim_end().len();
            out.truncate(len);
        }
        if out.contains('\0') {
            return Err(invalid());
        }
        values.insert(name.to_owned(), out);
        if values.len() > 512 {
            return Err("Máximo de 512 variáveis por arquivo.".into());
        }
    }
    Ok(values)
}

fn expands(s: &str) -> bool {
    s.starts_with(|c: char| c == '{' || c == '(' || c == '_' || c.is_ascii_alphanumeric())
}

pub(crate) fn encode(name: &str, value: &str, out: &mut String) {
    out.push_str(name);
    out.push_str("=\"");
    for c in value.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '"' | '\\' | '$' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push_str("\"\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_comments_quotes_crlf_and_multiline() {
        let map = parse(
            "\u{feff}export A = abc#def # note\r\nB=' price $OTHER '\r\nC=\"one\ntwo\" # x\n",
        )
        .unwrap();
        assert_eq!(&*map["A"], "abc#def");
        assert_eq!(&*map["B"], " price $OTHER ");
        assert_eq!(&*map["C"], "one\ntwo");
    }

    #[test]
    fn rejects_ambiguous_input_without_echo() {
        for text in [
            "A=one\nA=private",
            "invalid name=private",
            "A=\"private",
            "A=$private",
            "A=$(private)",
            "A=\"private\" extra",
        ] {
            assert!(!parse(text).unwrap_err().contains("private"));
        }
    }

    #[test]
    fn round_trip() {
        let mut file = String::new();
        let original = "  '$PATH, #, \n\\ and \"\r\t!";
        encode("NAME", original, &mut file);
        assert_eq!(&*parse(&file).unwrap()["NAME"], original);
    }
}
