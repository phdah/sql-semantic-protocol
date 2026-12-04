//! Single owner of the canonical layer identity lookup for the physical suites.

use sql_semantic_protocol::AnalysisBundle;

/// The canonical layer identity for one configured input id.
pub fn layer_id(bundle: &AnalysisBundle, input_id: &str) -> String {
    bundle
        .layers()
        .iter()
        .find(|layer| layer.input_id() == input_id)
        .expect("layer for input id")
        .id()
        .to_string()
}
