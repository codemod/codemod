//! Codemod 1.x's `codemod:metrics` (`useMetricAtom`), for transforms that
//! run in 2.1 compatibility mode (`crate::ast_grep::compat`) only. 2.0
//! removed the module: a transform reports what it counted by returning
//! `{ edit, data }`. Hundreds of registry packages still import it, so in
//! compatibility mode `codemod:metrics` (and `codemod/metrics`) resolves to
//! this module again, and its first use in a run is reported as deprecated
//! (`codemod/metrics` in `sandbox::runtime_module::DEPRECATED`).
//!
//! The counts go to a [`MetricsContext`] the host shares across the files it
//! groups, as 1.x did (a `jssg test` case, a `jssg run`), so `getEntries()`
//! sees every file's counts. The host reads them back: `jssg test` checks
//! them against the case's `metrics.json` as 1.x did, `jssg run` keeps them
//! in its report's `metrics`. Outside compatibility mode importing the
//! module stays an error that says what replaced it.

use rquickjs::class::Trace;
use rquickjs::module::{Declarations, Exports, ModuleDef};
use rquickjs::{prelude::Opt, Class, Ctx, JsLifetime, Object, Result};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The name the compatibility resolver gives `codemod:metrics`. No other
/// resolver answers it, so code can only reach the module through
/// `codemod:metrics` in compatibility mode.
pub const MODULE_NAME: &str = "codemod-internal:metrics-v1";

/// The deprecated API, as `sandbox::runtime_module::DEPRECATED` names it.
pub const DEPRECATED_API: &str = "codemod/metrics";

/// A metric's labels: keys sorted, values as `String(value)`.
type Cardinality = Vec<(String, String)>;

/// One count of a metric, as 1.x's `getEntries()` and `metrics.json` give it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MetricEntry {
    pub cardinality: BTreeMap<String, String>,
    pub count: u64,
}

/// What [`MetricsContext::get_all`] gives: entries by metric name, each
/// metric's entries sorted by their labels.
pub type MetricsData = BTreeMap<String, Vec<MetricEntry>>;

/// The counts `useMetricAtom` atoms record. Clones share them.
#[derive(Clone, Default)]
pub struct MetricsContext {
    data: Arc<Mutex<BTreeMap<String, BTreeMap<Cardinality, u64>>>>,
    /// A transform loaded the module with this context.
    loaded: Arc<AtomicBool>,
}

impl std::fmt::Debug for MetricsContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MetricsContext")
            .field(&self.get_all())
            .finish()
    }
}

/// Two contexts are the same when they share their counts.
impl PartialEq for MetricsContext {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
    }
}

impl Eq for MetricsContext {}

unsafe impl<'js> JsLifetime<'js> for MetricsContext {
    type Changed<'to> = MetricsContext;
}

impl MetricsContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add `amount` to the metric's count for these labels.
    pub fn increment(&self, metric: &str, mut cardinality: Cardinality, amount: u64) {
        cardinality.sort();
        let mut data = self.data.lock().unwrap_or_else(|e| e.into_inner());
        *data
            .entry(metric.to_string())
            .or_default()
            .entry(cardinality)
            .or_default() += amount;
    }

    /// One metric's entries.
    pub fn get(&self, metric: &str) -> Vec<MetricEntry> {
        let data = self.data.lock().unwrap_or_else(|e| e.into_inner());
        data.get(metric).map(entries).unwrap_or_default()
    }

    /// Every metric's entries.
    pub fn get_all(&self) -> MetricsData {
        let data = self.data.lock().unwrap_or_else(|e| e.into_inner());
        data.iter()
            .map(|(name, counts)| (name.clone(), entries(counts)))
            .collect()
    }

    /// Whether a transform imported `codemod:metrics` with this context,
    /// counted or not: only then does a host check what it counted.
    pub fn loaded(&self) -> bool {
        self.loaded.load(Ordering::Relaxed)
    }

    pub fn is_empty(&self) -> bool {
        let data = self.data.lock().unwrap_or_else(|e| e.into_inner());
        data.values().all(BTreeMap::is_empty)
    }
}

fn entries(counts: &BTreeMap<Cardinality, u64>) -> Vec<MetricEntry> {
    counts
        .iter()
        .map(|(cardinality, count)| MetricEntry {
            cardinality: cardinality.iter().cloned().collect(),
            count: *count,
        })
        .collect()
}

/// 1.x's `MetricAtom`.
#[derive(Clone)]
#[rquickjs::class]
pub struct MetricAtom {
    name: String,
    context: MetricsContext,
}

impl Trace<'_> for MetricAtom {
    fn trace<'a>(&self, _tracer: rquickjs::class::Tracer<'a, '_>) {}
}

unsafe impl<'js> JsLifetime<'js> for MetricAtom {
    type Changed<'to> = MetricAtom;
}

#[rquickjs::methods]
impl MetricAtom {
    /// `increment(cardinality?, amount?)`, as 1.x: labels whose value is
    /// `null` or `undefined` are left out, the others are `String(value)`;
    /// the amount is a whole number of at least 0, and 1 when it is not a
    /// number.
    #[qjs(rename = "increment")]
    pub fn increment<'js>(
        &self,
        cardinality: Opt<rquickjs::Value<'js>>,
        amount: Opt<rquickjs::Value<'js>>,
    ) -> Result<()> {
        let amount = match amount.0 {
            Some(value) if value.is_int() => value.as_int().unwrap_or(1).max(0) as u64,
            Some(value) if value.is_float() => match value.as_float() {
                Some(amount) if amount.is_finite() => amount.max(0.0) as u64,
                _ => 1,
            },
            _ => 1,
        };
        let mut pairs = Vec::new();
        if let Some(labels) = cardinality.0.as_ref().and_then(|value| value.as_object()) {
            for key in labels.keys::<String>() {
                let key = key?;
                let value: rquickjs::Value = labels.get(&key)?;
                if value.is_undefined() || value.is_null() {
                    continue;
                }
                pairs.push((key, value.get::<rquickjs::Coerced<String>>()?.0));
            }
        }
        self.context.increment(&self.name, pairs, amount);
        Ok(())
    }

    /// The metric's `{ cardinality, count }` entries so far.
    #[qjs(rename = "getEntries")]
    pub fn get_entries<'js>(&self, ctx: Ctx<'js>) -> Result<rquickjs::Array<'js>> {
        let list = rquickjs::Array::new(ctx.clone())?;
        for (index, entry) in self.context.get(&self.name).iter().enumerate() {
            let item = Object::new(ctx.clone())?;
            let labels = Object::new(ctx.clone())?;
            for (key, value) in &entry.cardinality {
                labels.set(key.as_str(), value.as_str())?;
            }
            item.set("cardinality", labels)?;
            item.set("count", entry.count)?;
            list.set(index, item)?;
        }
        Ok(list)
    }

    #[qjs(get, rename = "name")]
    pub fn name(&self) -> String {
        self.name.clone()
    }
}

/// The module `codemod:metrics` resolves to in compatibility mode. Counts
/// go to the context's [`MetricsContext`] userdata (a fresh one when the
/// host stored none). Loading it reports the deprecated API once.
pub struct MetricsV1Module;

impl ModuleDef for MetricsV1Module {
    fn declare(declare: &Declarations) -> Result<()> {
        declare.declare("useMetricAtom")?;
        declare.declare("MetricAtom")?;
        declare.declare("default")?;
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        let context = match ctx.userdata::<MetricsContext>() {
            Some(context) => context.clone(),
            None => {
                let context = MetricsContext::new();
                // Only fails when one was stored meanwhile; this one is
                // used either way.
                let _ = ctx.store_userdata(context.clone());
                context
            }
        };
        context.loaded.store(true, Ordering::Relaxed);
        crate::sandbox::runtime_module::deprecated(ctx, DEPRECATED_API);

        let use_metric_atom = rquickjs::Function::new(
            ctx.clone(),
            move |name: rquickjs::Coerced<String>| -> Result<MetricAtom> {
                Ok(MetricAtom {
                    name: name.0,
                    context: context.clone(),
                })
            },
        )?;
        let default = Object::new(ctx.clone())?;
        Class::<MetricAtom>::define(&default)?;
        default.set("useMetricAtom", use_metric_atom.clone())?;
        exports.export("useMetricAtom", use_metric_atom)?;
        exports.export("MetricAtom", Class::<MetricAtom>::create_constructor(ctx)?)?;
        exports.export("default", default)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_counted_in_any_order() {
        let metrics = MetricsContext::new();
        let label = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>()
        };
        metrics.increment("m", label(&[("a", "1"), ("b", "2")]), 1);
        metrics.increment("m", label(&[("b", "2"), ("a", "1")]), 2);
        metrics.increment("m", label(&[]), 5);
        assert_eq!(
            metrics.get("m"),
            vec![
                MetricEntry {
                    cardinality: BTreeMap::new(),
                    count: 5
                },
                MetricEntry {
                    cardinality: [("a", "1"), ("b", "2")]
                        .iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                    count: 3
                },
            ]
        );
        assert!(!metrics.is_empty());
        assert!(MetricsContext::new().is_empty());
        assert_eq!(metrics, metrics.clone());
        assert_ne!(metrics, MetricsContext::new());
    }
}
