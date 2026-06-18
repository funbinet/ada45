pub mod types;

pub mod domain;
pub mod kerberos;
pub mod shares;
pub mod graph;
pub mod validation;

use types::Category;

/// Build the static registry of all available categories and tools.
pub fn build_registry() -> Vec<&'static Category> {
    vec![
        &domain::DOMAIN_CAT,
        &kerberos::KERBEROS_CAT,
        &shares::SHARES_CAT,
        &graph::GRAPH_CAT,
        &validation::VALIDATION_CAT,
    ]
}
