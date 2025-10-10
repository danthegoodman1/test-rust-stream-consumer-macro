use serde_json::Value;

pub struct Consumer {
    pub key: &'static str,
    pub produces: Option<&'static str>,
    pub func: fn(&Value) -> Option<Vec<Value>>,
}

impl Consumer {
    pub fn consumes(&self) -> &'static str {
        self.key
    }
    pub fn produces(&self) -> Option<&'static str> {
        self.produces
    }
    pub fn execute(&self, v: &Value) -> Option<Vec<Value>> {
        (self.func)(v)
    }
}

inventory::collect!(Consumer);

/// Iterate all registered consumers.
pub fn all() -> impl Iterator<Item = &'static Consumer> {
    inventory::iter::<Consumer>.into_iter()
}
