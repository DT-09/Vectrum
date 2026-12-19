use std::collections::BTreeMap;

use serde_json::{json, Value};
use vectrum::{analyze, Compatibility, Contract, DependencyGraph};

fn contract(value: Value) -> Contract {
    let mut entities = BTreeMap::new();
    entities.insert("root".to_string(), value);
    Contract {
        name: "fixture".to_string(),
        format: "json_schema".to_string(),
        entities,
    }
}

fn empty_contract() -> Contract {
    Contract {
        name: "fixture".to_string(),
        format: "json_schema".to_string(),
        entities: BTreeMap::new(),
    }
}

fn classify(before: Value, after: Value) -> Compatibility {
    analyze(
        &contract(before),
        &contract(after),
        &DependencyGraph::default(),
    )
    .compatibility
}

#[test]
fn declared_type_change_is_breaking() {
    assert_eq!(
        classify(json!({"type": "string"}), json!({"type": "integer"})),
        Compatibility::Breaking
    );
}

#[test]
fn enum_narrowing_is_breaking() {
    assert_eq!(
        classify(
            json!({"type": "string", "enum": ["draft", "published"]}),
            json!({"type": "string", "enum": ["published"]})
        ),
        Compatibility::Breaking
    );
}

#[test]
fn newly_required_property_is_breaking() {
    assert_eq!(
        classify(
            json!({"type": "object", "required": ["id"]}),
            json!({"type": "object", "required": ["id", "name"]})
        ),
        Compatibility::Breaking
    );
}

#[test]
fn newly_deprecated_contract_element_requires_review() {
    assert_eq!(
        classify(
            json!({"type": "string"}),
            json!({"type": "string", "deprecated": true})
        ),
        Compatibility::ReviewRequired
    );
}

#[test]
fn unclassified_modification_requires_review() {
    assert_eq!(
        classify(
            json!({"type": "string", "description": "old"}),
            json!({"type": "string", "description": "new"})
        ),
        Compatibility::ReviewRequired
    );
}

#[test]
fn added_entity_is_compatible_under_the_current_policy() {
    let report = analyze(
        &empty_contract(),
        &contract(json!({"type": "string"})),
        &DependencyGraph::default(),
    );
    assert_eq!(report.compatibility, Compatibility::Compatible);
    assert_eq!(report.changes.len(), 1);
    assert_eq!(report.changes[0].compatibility, Compatibility::Compatible);
}

#[test]
fn removed_entity_is_breaking_under_the_current_policy() {
    let report = analyze(
        &contract(json!({"type": "string"})),
        &empty_contract(),
        &DependencyGraph::default(),
    );
    assert_eq!(report.compatibility, Compatibility::Breaking);
}
