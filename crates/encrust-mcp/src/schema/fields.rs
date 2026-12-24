//! Fields a call names that its tool has not, at any depth: serde drops them without a word.

use rmcp::model::JsonObject;
use serde_json::Value;

/// Refuses the first field of `arguments` the tool's portable `schema` does not list, named by
/// its path with the fields there are.
pub fn check_fields(arguments: &JsonObject, schema: &JsonObject) -> Result<(), String> {
    check_object(arguments, schema, "")
}

fn check_object(object: &JsonObject, schema: &JsonObject, path: &str) -> Result<(), String> {
    let Some(Value::Object(known)) = schema.get("properties") else {
        return Ok(());
    };
    for (name, value) in object {
        let at = match path {
            "" => name.clone(),
            _ => format!("{path}.{name}"),
        };
        let Some(field) = known.get(name) else {
            let names: Vec<&str> = known.keys().map(String::as_str).collect();
            let within = match path {
                "" => "the tool".to_owned(),
                _ => format!("`{path}`"),
            };
            return Err(format!(
                "there is no `{at}`; {within} takes {}",
                names.join(", ")
            ));
        };
        check_value(value, field, &at)?;
    }
    Ok(())
}

fn check_value(value: &Value, schema: &Value, path: &str) -> Result<(), String> {
    match (value, schema.as_object()) {
        (Value::Object(object), Some(schema)) => check_object(object, schema, path),
        (Value::Array(items), Some(schema)) => match schema.get("items") {
            Some(of) => (items.iter().enumerate())
                .try_for_each(|(index, item)| check_value(item, of, &format!("{path}[{index}]"))),
            None => Ok(()),
        },
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn checked(arguments: &Value) -> Result<(), String> {
        let schema = json!({"properties": {
            "job": {"type": "string"},
            "shape": {"type": "object", "properties": {
                "holes": {"type": "array", "items": {"properties": {"at_mm": {}}}}
            }},
            "free": {"type": "object"}
        }});
        let of = |value: &Value| value.as_object().expect("an object").clone();
        check_fields(&of(arguments), &of(&schema))
    }

    #[test]
    fn a_field_no_schema_lists_is_named_by_its_path() {
        let first = checked(&json!({"jbo": "a"})).expect_err("a slip at the top");
        assert!(first.contains("`jbo`") && first.contains("job"), "{first}");
        let deep = json!({"job": "a", "shape": {"holes": [{"at_mm": 1}, {"at": 1}]}});
        let deep = checked(&deep).expect_err("a slip in a list");
        assert!(deep.contains("`shape.holes[1].at`"), "{deep}");
    }

    #[test]
    fn fields_listed_or_left_open_pass() {
        let known = json!({"job": "a", "shape": {"holes": [{"at_mm": 1}]}, "free": {"any": 1}});
        assert_eq!(checked(&known), Ok(()));
    }
}
