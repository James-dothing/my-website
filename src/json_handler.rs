use serde_json::{Value, Map};

pub fn database_to_json(data: Vec<Vec<(String, String)>>) -> Value {
    let result: Vec<Value> = data
        .into_iter()
        .map(|group| {
            let mut object = Map::new();

            for (key, value) in group {
                object.insert(key, Value::String(value));
            }

            Value::Object(object)
        })
        .collect();

    Value::Array(result)
}