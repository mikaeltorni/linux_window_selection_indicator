//! GNOME's enabled-extensions list, as `gsettings` prints and accepts it.

use crate::logging::trace;

/// Add one extension to a printed list.
///
/// Parameters: printed - list such as `['a@b']` or `@as []`; uuid - extension to add.
/// Returns: the new list text, None when already listed, or an error when unreadable.
pub fn with_extension(printed: &str, uuid: &str) -> Result<Option<String>, String> {
    trace(&format!("with_extension({printed:?}, {uuid:?})"));
    let mut names =
        parse(printed).ok_or_else(|| format!("unreadable extension list: {printed}"))?;
    let updated = if names.iter().any(|name| name == uuid) {
        None
    } else {
        names.push(uuid.to_owned());
        let quoted: Vec<String> = names.iter().map(|name| quote(name)).collect();
        Some(format!("[{}]", quoted.join(", ")))
    };
    trace(&format!("with_extension -> {updated:?}"));
    Ok(updated)
}

/// Read a GVariant list of strings.
///
/// Parameters: printed - list text with an optional `@as` type prefix.
/// Returns: the strings, or None when the text is not such a list.
fn parse(printed: &str) -> Option<Vec<String>> {
    trace(&format!("parse({printed:?})"));
    let text = printed.trim();
    let text = text.strip_prefix("@as").unwrap_or(text).trim();
    let mut rest = text.strip_prefix('[')?.strip_suffix(']')?.trim();
    let mut names = Vec::new();
    while !rest.is_empty() {
        let (name, after) = parse_string(rest)?;
        names.push(name);
        rest = after.trim_start();
        if !rest.is_empty() {
            rest = rest.strip_prefix(',')?.trim_start();
            if rest.is_empty() {
                return None;
            }
        }
    }
    trace(&format!("parse -> {names:?}"));
    Some(names)
}

/// Read one quoted string; only backslashes and quotes may be escaped.
///
/// Parameters: text - input starting at the opening quote.
/// Returns: the string and the text after it, or None when malformed.
fn parse_string(text: &str) -> Option<(String, &str)> {
    trace(&format!("parse_string({text:?})"));
    let mut characters = text.char_indices();
    let (_, quote) = characters
        .next()
        .filter(|(_, first)| matches!(first, '\'' | '"'))?;
    let mut value = String::new();
    while let Some((index, character)) = characters.next() {
        match character {
            '\\' => {
                let (_, escaped) = characters.next()?;
                value.push(matches!(escaped, '\\' | '\'' | '"').then_some(escaped)?);
            }
            _ if character == quote => {
                trace(&format!("parse_string -> {value:?}"));
                return Some((value, &text[index + 1..]));
            }
            _ => value.push(character),
        }
    }
    trace("parse_string -> None");
    None
}

/// Quote one string for a GVariant list.
///
/// Parameters: name - plain string.
/// Returns: the string in single quotes with special characters escaped.
fn quote(name: &str) -> String {
    trace(&format!("quote({name:?})"));
    let quoted = format!("'{}'", name.replace('\\', "\\\\").replace('\'', "\\'"));
    trace(&format!("quote -> {quoted}"));
    quoted
}

#[cfg(test)]
mod tests {
    use super::with_extension;

    /// Lists GNOME can print gain the extension once and keep their order.
    ///
    /// Parameters: None.
    /// Returns: None.
    #[test]
    fn adds_a_missing_extension_once() {
        println!("parameters=none");
        let cases = [
            ("@as []", Some("['new@local']")),
            ("[]", Some("['new@local']")),
            ("['a@b', 'c@d']", Some("['a@b', 'c@d', 'new@local']")),
            (r#"["it's"]"#, Some(r"['it\'s', 'new@local']")),
            (r"['back\\slash']", Some(r"['back\\slash', 'new@local']")),
            ("['xnew@local']", Some("['xnew@local', 'new@local']")),
            ("['new@local', 'a@b']", None),
        ];
        for (printed, expected) in cases {
            let updated = with_extension(printed, "new@local").unwrap();
            assert_eq!(updated.as_deref(), expected, "{printed}");
        }
        println!("None");
    }

    /// Unreadable text is an error, so the user's list is never overwritten.
    ///
    /// Parameters: None.
    /// Returns: None.
    #[test]
    fn refuses_unreadable_lists() {
        println!("parameters=none");
        for printed in [
            "",
            "nothing",
            "['a'",
            "['a' 'b']",
            "['a',]",
            "['a]",
            "[a]",
            r"['\u0041']",
        ] {
            assert!(with_extension(printed, "new@local").is_err(), "{printed}");
        }
        println!("None");
    }
}
