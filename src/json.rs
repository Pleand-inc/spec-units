use std::fmt::{self, Write};

pub enum Json {
    Null,
    Bool(bool),
    Number(usize),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

impl Json {
    #[must_use]
    pub fn text(value: &str) -> Json {
        Json::Text(value.to_string())
    }

    #[must_use]
    pub fn text_or_null(value: Option<&str>) -> Json {
        match value {
            Some(value) => Json::text(value),
            None => Json::Null,
        }
    }

    #[must_use]
    pub fn number_or_null(value: Option<usize>) -> Json {
        match value {
            Some(value) => Json::Number(value),
            None => Json::Null,
        }
    }

    #[must_use]
    pub fn list_of_texts(values: &[String]) -> Json {
        Json::List(values.iter().map(|value| Json::text(value)).collect())
    }

    #[must_use]
    pub fn printed(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Json {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Json::Null => formatter.write_str("null"),
            Json::Bool(true) => formatter.write_str("true"),
            Json::Bool(false) => formatter.write_str("false"),
            Json::Number(value) => write!(formatter, "{value}"),
            Json::Text(value) => print_text(value, formatter),
            Json::List(items) => {
                formatter.write_str("[")?;
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(",")?;
                    }
                    item.fmt(formatter)?;
                }
                formatter.write_str("]")
            }
            Json::Object(fields) => {
                formatter.write_str("{")?;
                for (index, (name, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(",")?;
                    }
                    print_text(name, formatter)?;
                    formatter.write_str(":")?;
                    value.fmt(formatter)?;
                }
                formatter.write_str("}")
            }
        }
    }
}

fn print_text(value: &str, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("\"")?;
    for character in value.chars() {
        match character {
            '"' => formatter.write_str("\\\"")?,
            '\\' => formatter.write_str("\\\\")?,
            '\n' => formatter.write_str("\\n")?,
            '\r' => formatter.write_str("\\r")?,
            '\t' => formatter.write_str("\\t")?,
            character if u32::from(character) < 0x20 => {
                write!(formatter, "\\u{:04x}", u32::from(character))?;
            }
            character => formatter.write_char(character)?,
        }
    }
    formatter.write_str("\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_prints_its_fields_in_order_on_one_line() {
        let value = Json::Object(vec![
            ("version", Json::Number(1)),
            ("ok", Json::Bool(false)),
            ("unit", Json::Null),
            (
                "names",
                Json::list_of_texts(&["a".to_string(), "b".to_string()]),
            ),
        ]);
        assert_eq!(
            value.printed(),
            r#"{"version":1,"ok":false,"unit":null,"names":["a","b"]}"#
        );
    }

    #[test]
    fn a_text_escapes_quotes_backslashes_and_control_characters() {
        let value = Json::text("a \"b\" \\ c\nd\te\u{1}");
        assert_eq!(value.printed(), r#""a \"b\" \\ c\nd\te\u0001""#);
    }

    #[test]
    fn a_text_keeps_characters_beyond_ascii() {
        assert_eq!(Json::text("명세 ✓").printed(), "\"명세 ✓\"");
    }
}
