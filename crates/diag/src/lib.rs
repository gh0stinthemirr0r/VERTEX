//! What is wrong with a device, and why.
//!
//! Facts are read from a live device or from a support file. Health checks
//! judge them, two sets of facts can be compared around a change, and guided
//! procedures collect evidence for and against the possible causes.

mod bundle;
mod compare;
mod facts;
mod health;
mod knowledge;
mod observe;
mod offline;
mod runbook;
mod text;

pub use bundle::{Bundle, BundleError, BundleFile, Found, FoundLines};
pub use compare::{Difference, compare};
pub use facts::{Facts, Part, capture};
pub use health::{Grade, Health, check, needs};
pub use knowledge::{
    CommandInfo, CounterInfo, Release, command_reference, counter, counters, release, signatures,
};
pub use observe::{Observer, noticeable};
pub use offline::from_bundle;
pub use runbook::{
    Cause, Clue, Conclusion, Hit, Input, Runbook, Step, StepResult, Suspect, Test, conclude, run_step,
    runbook, runbooks,
};
pub use text::{Output, render, run_command};
