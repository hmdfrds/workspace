//! The table of all requests (D6). A feature adds its own; every door then has them, with their rights and their text.

use crate::app::App;
use schemars::{SchemaGenerator, generate::SchemaSettings};
use serde_json::Value;
use workspace_api::{Access, Call, Caller, Reason, Refusal};

type Handler = Box<dyn Fn(&App, &Caller, Value) -> Result<Value, Refusal> + Send + Sync>;

pub struct Entry {
    pub name: &'static str,
    pub access: Access,
    pub about: &'static str,
    schema: fn() -> Value,
    handler: Handler,
}

#[derive(Default)]
pub struct Registry {
    entries: Vec<Entry>,
}

impl Registry {
    pub fn on<C: Call>(&mut self, handler: fn(&App, &Caller, C) -> Result<C::Reply, Refusal>) {
        self.entries.push(Entry {
            name: C::NAME,
            access: C::ACCESS,
            about: C::ABOUT,
            schema: schema::<C>,
            handler: Box::new(move |app, caller, params| {
                // No parameters at all is the same as none given.
                let params = if params.is_null() { Value::Object(serde_json::Map::new()) } else { params };
                let call = serde_json::from_value(params)
                    .map_err(|error| Refusal::invalid(format!("The request {} is wrong: {error}.", C::NAME)))?;
                serde_json::to_value(handler(app, caller, call)?).map_err(|error| {
                    Refusal::new(Reason::Unavailable, format!("The answer could not be sent: {error}"))
                })
            }),
        });
    }

    /// What a caller is told about. What it may not do is not listed.
    pub fn offered_to<'a>(&'a self, caller: &'a Caller) -> impl Iterator<Item = &'a Entry> {
        self.entries.iter().filter(|entry| caller.may(entry.access))
    }

    /// `None` when there is no request of that name.
    pub fn run(&self, app: &App, caller: &Caller, name: &str, params: Value) -> Option<Result<Value, Refusal>> {
        let entry = self.entries.iter().find(|entry| entry.name == name)?;
        if !caller.may(entry.access) {
            return Some(Err(Refusal::new(Reason::NotAllowed, format!("Only Firda can do this: {name}."))));
        }
        Some((entry.handler)(app, caller, params))
    }
}

impl Entry {
    /// The parameters as a JSON Schema, for the AI.
    pub fn schema(&self) -> Value {
        (self.schema)()
    }
}

fn schema<C: Call>() -> Value {
    // Everything in place and no `$ref`: some model providers accept only that in a tool.
    let settings = SchemaSettings::draft2020_12().with(|settings| {
        settings.inline_subschemas = true;
        settings.meta_schema = None;
    });
    SchemaGenerator::new(settings).into_root_schema_for::<C>().to_value()
}

#[cfg(test)]
mod tests {
    use crate::features;
    use std::collections::HashSet;
    use workspace_api::Caller;

    #[test]
    fn every_name_is_there_once_and_the_ai_is_offered_only_its_own() {
        let registry = features::all();
        let names: HashSet<_> = registry.entries.iter().map(|entry| entry.name).collect();
        assert_eq!(names.len(), registry.entries.len());
        let offered: Vec<_> = registry.offered_to(&Caller::ai(None)).map(|entry| entry.name).collect();
        assert!(offered.contains(&"create") && !offered.iter().any(|name| name.starts_with("chat_")), "{offered:?}");
    }

    #[test]
    fn tools_have_plain_schemas_and_an_explanation() {
        let registry = features::all();
        for entry in registry.offered_to(&Caller::ai(None)) {
            let schema = entry.schema();
            assert_eq!(schema["type"], "object", "{}", entry.name);
            assert!(!schema.to_string().contains("$ref"), "{} refers to something: {schema}", entry.name);
            assert!(entry.about.len() > 30, "{}", entry.name);
        }
    }
}
