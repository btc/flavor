use flavor_common::from_repo_root;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;

pub fn get_or_insert_with<Key, F, Value>(
    key: Key,
    f: F,
) -> anyhow::Result<Value>
where
    Key: AsRef<str>,
    F: FnOnce() -> Value,
    Value: Serialize + DeserializeOwned,
{
    let parent = from_repo_root("debug/cache");
    fs::create_dir_all(&parent)?;
    let path = parent.join(key.as_ref());
    let result = fs::read_to_string(&path);
    match result {
        Ok(s) => {
            let value: Value = serde_json::from_str(&s)?;
            Ok(value)
        }
        Err(_) => {
            let value = f();
            let s = serde_json::to_string(&value)?;
            fs::write(&path, s)?;
            Ok(value)
        }
    }
}

pub fn maybe_get_or_insert_with<Key, F, Value>(
    key: Key,
    f: F,
) -> anyhow::Result<Value>
    where
        Key: AsRef<str>,
        F: FnOnce() -> anyhow::Result<Value>,
        Value: Serialize + DeserializeOwned,
{
    let parent = from_repo_root("debug/cache");
    fs::create_dir_all(&parent)?;
    let path = parent.join(key.as_ref());
    let result = fs::read_to_string(&path);
    match result {
        Ok(s) => {
            let value: Value = serde_json::from_str(&s)?;
            Ok(value)
        }
        Err(_) => {
            let value = f()?;
            let s = serde_json::to_string(&value)?;
            fs::write(&path, s)?;
            Ok(value)
        }
    }
}

mod tests {
    use crate::cache::get_or_insert_with;

    #[test]
    fn test_get() -> anyhow::Result<()> {
        let v = get_or_insert_with("test", || 1)?;
        Ok(())
    }
}