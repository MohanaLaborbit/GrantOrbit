//! Inferred research labels, from one taxonomy shared with the user interface.
use serde::Deserialize;
use std::{
    collections::{BTreeSet, HashMap},
    sync::OnceLock,
};

#[derive(Deserialize)]
struct Subject {
    id: String,
    label: String,
    terms: Vec<String>,
    #[serde(default)]
    broader: Vec<String>,
}
#[derive(Deserialize)]
struct Group {
    label: String,
    terms: Vec<String>,
    children: Vec<Subject>,
}
#[derive(Deserialize)]
struct Taxonomy {
    groups: Vec<Group>,
}
struct Rule {
    words: Vec<String>,
    labels: Vec<String>,
}
static RULES: OnceLock<HashMap<String, Vec<Rule>>> = OnceLock::new();
fn tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
fn rules() -> &'static HashMap<String, Vec<Rule>> {
    RULES.get_or_init(|| {
        let taxonomy: Taxonomy = serde_json::from_str(include_str!("../research-areas.json"))
            .expect("valid research taxonomy");
        let subjects = taxonomy
            .groups
            .iter()
            .flat_map(|g| {
                g.children
                    .iter()
                    .map(move |s| (s.id.as_str(), (s, g.label.as_str())))
            })
            .collect::<HashMap<_, _>>();
        fn labels_for(
            id: &str,
            subjects: &HashMap<&str, (&Subject, &str)>,
            labels: &mut BTreeSet<String>,
            visited: &mut BTreeSet<String>,
        ) {
            if !visited.insert(id.into()) {
                return;
            }
            if let Some((subject, group)) = subjects.get(id) {
                labels.insert(subject.label.clone());
                labels.insert((*group).into());
                for id in &subject.broader {
                    labels_for(id, subjects, labels, visited);
                }
            }
        }
        let mut index: HashMap<String, Vec<Rule>> = HashMap::new();
        let mut add = |term: &str, labels: Vec<String>| {
            let words = tokens(term);
            if let Some(first) = words.first() {
                index
                    .entry(first.clone())
                    .or_default()
                    .push(Rule { words, labels });
            }
        };
        for group in &taxonomy.groups {
            for term in &group.terms {
                add(term, vec![group.label.clone()]);
            }
            for subject in &group.children {
                let mut labels = BTreeSet::new();
                labels_for(&subject.id, &subjects, &mut labels, &mut BTreeSet::new());
                for term in &subject.terms {
                    add(term, labels.iter().cloned().collect());
                }
            }
        }
        index
    })
}
pub fn classify(title: &str, description: &str, keywords: &[String]) -> Vec<String> {
    let mut labels = BTreeSet::new();
    // Keep field boundaries: the end of one keyword cannot form a phrase with another.
    for field in std::iter::once(title)
        .chain(std::iter::once(description))
        .chain(keywords.iter().map(String::as_str))
    {
        let text = tokens(field);
        for (i, word) in text.iter().enumerate() {
            if let Some(candidates) = rules().get(word) {
                for rule in candidates {
                    if text.get(i..i + rule.words.len()) == Some(rule.words.as_slice()) {
                        labels.extend(rule.labels.iter().cloned());
                    }
                }
            }
        }
    }
    labels.into_iter().collect()
}
