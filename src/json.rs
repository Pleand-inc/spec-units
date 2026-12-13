pub enum Json {
    Null,
    Bool(bool),
    Number(usize),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

impl Json {
    pub fn text(value: &str) -> Json {
        Json::Text(value.to_string())
    }

    pub fn text_or_null(value: Option<&str>) -> Json {
        match value {
            Some(value) => Json::text(value),
            None => Json::Null,
        }
    }

    pub fn number_or_null(value: Option<usize>) -> Json {
        match value {
            Some(value) => Json::Number(value),
            None => Json::Null,
        }
    }

    pub fn list_of_texts(values: &[String]) -> Json {
        Json::List(values.iter().map(|value| Json::text(value)).collect())
    }

    pub fn printed(&self) -> String {
        let mut out = String::new();
        self.print_into(&mut out);
        out
    }

    fn print_into(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(true) => out.push_str("true"),
            Json::Bool(false) => out.push_str("false"),
            Json::Number(value) => out.push_str(&value.to_string()),
            Json::Text(value) => print_text_into(value, out),
            Json::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.print_into(out);
                }
                out.push(']');
            }
            Json::Object(fields) => {
                out.push('{');
                for (index, (name, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    print_text_into(name, out);
                    out.push(':');
                    value.print_into(out);
                }
                out.push('}');
            }
        }
    }
}

fn print_text_into(value: &str, out: &mut String) {
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => out.push(character),
        }
    }
    out.push('"');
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
