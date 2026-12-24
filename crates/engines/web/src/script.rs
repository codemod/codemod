//! TypeScript as oxc reads it.

use oxc::allocator::Allocator;
use oxc::parser::Parser;
use oxc::span::SourceType;
use serde_json::json;

use crate::answers::{failure, message};

/// The syntax tree of a text as ESTree's JSON, with positions in bytes, and
/// where its comments start and end, which that does not have. Or what is
/// wrong with the text (`unparsed`), and at which byte (`at`), if oxc says.
pub(crate) fn tree(text: &[u8]) -> Vec<u8> {
    let text = match std::str::from_utf8(text) {
        Ok(text) => text,
        Err(why) => return failure(why),
    };
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, SourceType::ts()).parse();
    match parsed.errors.first() {
        Some(error) => {
            let label = error.labels.as_ref().and_then(|labels| labels.first());
            let at = label.map(|label| label.offset());
            message(&json!({ "unparsed": error.to_string(), "at": at }), &[])
        }
        None => message(
            &json!({}),
            parsed.program.to_estree_ts_json(false).as_bytes(),
        ),
    }
}
