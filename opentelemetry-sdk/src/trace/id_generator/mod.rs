use opentelemetry::trace::{SpanId, TraceId};
#[cfg(not(target_arch = "wasm32"))]
use rand::{rngs, Rng, SeedableRng};
#[cfg(not(target_arch = "wasm32"))]
use std::cell::RefCell;
use std::fmt;

/// Interface for generating IDs
pub trait IdGenerator: Send + Sync + fmt::Debug {
    /// Generate a new `TraceId`
    fn new_trace_id(&self) -> TraceId;

    /// Generate a new `SpanId`
    fn new_span_id(&self) -> SpanId;
}

/// Default [`IdGenerator`] implementation.
///
/// Generates Trace and Span ids using a random number generator.
#[derive(Clone, Debug, Default)]
pub struct RandomIdGenerator {
    _private: (),
}

impl IdGenerator for RandomIdGenerator {
    fn new_trace_id(&self) -> TraceId {
        #[cfg(not(target_arch = "wasm32"))]
        {
            CURRENT_RNG.with(|rng| TraceId::from(rng.borrow_mut().random::<u128>()))
        }
        #[cfg(target_arch = "wasm32")]
        {
            // For WASM, use JavaScript's crypto.getRandomValues() or Math.random()
            TraceId::from(wasm_random_u128())
        }
    }

    fn new_span_id(&self) -> SpanId {
        #[cfg(not(target_arch = "wasm32"))]
        {
            CURRENT_RNG.with(|rng| SpanId::from(rng.borrow_mut().random::<u64>()))
        }
        #[cfg(target_arch = "wasm32")]
        {
            // For WASM, use JavaScript's crypto.getRandomValues() or Math.random()
            SpanId::from(wasm_random_u64())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// Store random number generator for each thread
    static CURRENT_RNG: RefCell<rngs::SmallRng> = RefCell::new(rngs::SmallRng::from_os_rng());
}

#[cfg(target_arch = "wasm32")]
fn wasm_random_u64() -> u64 {
    // Use JavaScript's Math.random() to generate random numbers
    // Math.random() returns a value between 0 and 1, so we scale it
    let rand1 = (js_sys::Math::random() * (u32::MAX as f64)) as u32;
    let rand2 = (js_sys::Math::random() * (u32::MAX as f64)) as u32;
    ((rand1 as u64) << 32) | (rand2 as u64)
}

#[cfg(target_arch = "wasm32")]
fn wasm_random_u128() -> u128 {
    // Generate two u64s and combine them
    let high = wasm_random_u64() as u128;
    let low = wasm_random_u64() as u128;
    (high << 64) | low
}
