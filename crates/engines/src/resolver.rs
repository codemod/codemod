//! Module specifiers as files, the way Node.js and TypeScript find them. A
//! resolver remembers what it read of the disk, so one is made for each run.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

use oxc_resolver::{
    ResolveOptions, Resolver, TsconfigDiscovery, TsconfigOptions, TsconfigReferences,
};
use serde::Deserialize;
use serde_json::json;

use crate::lock;
use crate::{failure, message, read};

static RESOLVERS: LazyLock<Mutex<HashMap<u64, Arc<Resolver>>>> = LazyLock::new(Default::default);

/// Make a resolver, and return its number. Without a `tsconfig`, each
/// importing file's own counts.
pub(crate) fn open(tsconfig: &str) -> u64 {
    let number = crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    lock(&RESOLVERS).insert(number, Arc::new(resolver(tsconfig)));
    number
}

pub(crate) fn resolver(tsconfig: &str) -> Resolver {
    let tsconfig = if tsconfig.is_empty() {
        TsconfigDiscovery::Auto
    } else {
        TsconfigDiscovery::Manual(TsconfigOptions {
            config_file: tsconfig.into(),
            references: TsconfigReferences::Auto,
        })
    };
    let texts = |texts: &[&str]| texts.iter().map(|text| text.to_string()).collect();
    Resolver::new(ResolveOptions {
        extensions: texts(&[".js", ".ts", ".jsx", ".tsx", ".mjs", ".mts"]),
        condition_names: texts(&["module", "import", "node", "default"]),
        main_fields: texts(&["module", "main"]),
        tsconfig: Some(tsconfig),
        ..ResolveOptions::default()
    })
}

#[derive(Deserialize)]
struct Request {
    /// The directory of the importing file.
    from: String,
    name: String,
}

/// The file that a specifier means, or why it means none.
pub(crate) fn find(number: u64, input: &[u8]) -> Vec<u8> {
    let found = read::<Request>(input).and_then(|(asked, _)| {
        let resolver = lock(&RESOLVERS).get(&number).cloned();
        let resolver = resolver.ok_or("there is no such resolver")?;
        let found = resolver.resolve(Path::new(&asked.from), &asked.name);
        found
            .map(|found| found.full_path().to_string_lossy().into_owned())
            .map_err(|error| error.to_string())
    });
    match found {
        Ok(path) => message(&json!({ "path": path }), &[]),
        Err(why) => failure(why),
    }
}

pub(crate) fn close(number: u64) {
    lock(&RESOLVERS).remove(&number);
}
