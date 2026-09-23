//! Extra key/value pairs attached to every record.
//!
//! The crate knows nothing about where they come from. A service that wants a
//! trace id in its logs registers a closure that reads it from wherever it
//! lives — OpenTelemetry, a request-scoped value, a thread local — and lumelog
//! only asks for pairs and writes them down. That keeps this crate free of any
//! tracing dependency, and free of the version churn that comes with one.

use std::cell::Cell;

use once_cell::sync::OnceCell;

/// Produces the pairs attached to a record.
///
/// Called once per record that passes the level check, so it must be cheap.
pub type ContextProvider = Box<dyn Fn() -> Vec<(String, String)> + Send + Sync>;

static PROVIDER: OnceCell<ContextProvider> = OnceCell::new();

thread_local! {
    /// Guards against a provider that logs: without it, the call would ask for
    /// context again and recurse until the stack runs out.
    static INSIDE_PROVIDER: Cell<bool> = const { Cell::new(false) };
}

/// Registers the provider. Like the configuration, it is set once per process.
///
/// Returns `Err` if a provider is already registered; the first one stays in
/// place.
///
/// # Examples
/// ```rust
/// lumelog::set_context_provider(Box::new(|| {
///     vec![("request_id".to_string(), "7f3c".to_string())]
/// }))
/// .expect("no provider registered yet");
/// ```
///
/// A provider that reads the current OpenTelemetry span would look like this —
/// the crate itself stays out of it:
///
/// ```rust,ignore
/// lumelog::set_context_provider(Box::new(|| {
///     use opentelemetry::trace::TraceContextExt;
///
///     let cx = opentelemetry::Context::current();
///     let span = cx.span().span_context().clone();
///     if !span.is_valid() {
///         return vec![];
///     }
///
///     vec![("trace_id".to_string(), span.trace_id().to_string())]
/// }))
/// .expect("no provider registered yet");
/// ```
pub fn set_context_provider(provider: ContextProvider) -> Result<(), String> {
    PROVIDER
        .set(provider)
        .map_err(|_| String::from("Context provider can be set only once."))
}

/// Collects the pairs for the current record, or nothing when no provider is
/// registered — which is the case for every existing user of the crate.
pub(crate) fn context_pairs() -> Vec<(String, String)> {
    let Some(provider) = PROVIDER.get() else {
        return Vec::new();
    };

    INSIDE_PROVIDER.with(|inside| {
        if inside.get() {
            // The provider is logging. Returning empty breaks the cycle and
            // still lets that inner record through.
            return Vec::new();
        }

        inside.set(true);
        let pairs = provider();
        inside.set(false);

        pairs
    })
}
