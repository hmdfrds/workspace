//! One search over everything: documents, changes and the chat (R6). For the AI it is the memory that a long chat
//! loses.

use crate::{app::App, registry::Registry};
use workspace_api::{
    Refusal,
    documents::{Hit, Place, Search},
    repos::Work,
};

pub fn add(registry: &mut Registry) {
    registry.on::<Search>(|app, _, call| search(app, &call.text, call.limit.clamp(1, 100)));
}

fn search(app: &App, text: &str, limit: u32) -> Result<Vec<Hit>, Refusal> {
    let Some(query) = workspace_store::words(text) else { return Ok(Vec::new()) };
    // What was written down on purpose comes first. The chat comes last, because it repeats everything.
    let mut hits = app.store.search(text, limit)?;
    hits.extend(changes(app, text)?.into_iter().take(10));
    if let Some(session) = app.store.settings()?.and_then(|settings| settings.chat) {
        let messages = app.cache.search_messages(&query, &session, limit)?;
        hits.extend(messages.into_iter().map(|(id, passage, time)| Hit {
            place: Place::Message(id),
            title: "Chat".to_owned(),
            passage,
            time,
        }));
    }
    hits.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(hits)
}

/// Changes of the last list whose title, branch, key or number contains every word.
fn changes(app: &App, text: &str) -> Result<Vec<Hit>, Refusal> {
    let works: Vec<Work> = app.cache.get(super::repos::LAST_LIST)?.unwrap_or_default();
    let words: Vec<_> = text.split_whitespace().map(str::to_lowercase).collect();
    let mut hits = Vec::new();
    for part in works.into_iter().flat_map(|work| work.parts) {
        let change = &part.change;
        let number = change.number.map(|number| format!("#{number}")).unwrap_or_default();
        let branch = change.branch.as_deref().unwrap_or_default();
        let all = format!("{} {number} {branch} {} {}", change.title, change.keys.join(" "), change.id).to_lowercase();
        if words.iter().all(|word| all.contains(word)) {
            hits.push(Hit {
                place: Place::Change { repo: part.repo.clone(), commit: change.id.clone() },
                title: change.title.clone(),
                passage: [part.repo.as_str(), &number, branch]
                    .iter()
                    .filter(|s| !s.is_empty())
                    .copied()
                    .collect::<Vec<_>>()
                    .join(" · "),
                time: change.time * 1000,
            });
        }
    }
    Ok(hits)
}
