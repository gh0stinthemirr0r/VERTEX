//! Exact policy analysis.
//!
//! Every engine here answers from the same model: rules are sets of sessions,
//! and questions about them are set operations. Nothing is sampled or guessed;
//! where only a firewall can know the answer, the result says so.

pub mod analysis;
pub mod audit;
pub mod beside;
pub mod classify;
pub mod cleanup;
pub mod compile;
pub mod describe;
pub mod diff;
pub mod filter;
pub mod listed;
pub mod offers;
pub mod packet;
pub mod path;
pub mod reach;
pub mod regions;
pub mod route;
pub mod sets;
pub mod space;
pub mod tighten;
pub mod trace;
pub mod view;

pub use analysis::{Neighbour, Overlap, Standing, assess, assess_one, neighbours};
pub use beside::{Aside, beside};
pub use classify::{Classifier, Flow, Match, Session};
pub use cleanup::{CleanupOptions, CleanupPlan, CleanupReason, CleanupRule, plan_cleanup};
pub use compile::{CompiledRule, Context, Effect, EffectChange, Inactive, Policy, compile, compile_with};
pub use describe::{Extent, Region};
pub use diff::{Comparison, TrafficChange, compare, compare_within};
pub use filter::{Filter, FilterError, RuleIndex};
pub use listed::{Either, Listed, Values, Whole};
pub use packet::{Packet, PacketError};
pub use path::{Path, PathHop, Told, path};
pub use reach::{
    Answer, Asked, Beside, Decided, Depends, Exposure, Outside, Part, Question, Share, Shares, ZoneMatrix,
    ask, ask_with, exposure, judge_all, judge_variants, reachable_from, shares, sift, zone_matrix,
    zones_behind,
};
pub use regions::{Decision, Decisions, coalesce, decide};
pub use route::{Egress, Fib, Hop, Route, RouteSource, RouteTable, Towards};
pub use sets::{Atom, AtomSet, ZoneSet};
pub use space::{AddrSet, Condition, Cube, Facts, Key, Ports, Space, UserSet, is_placeholder};
pub use tighten::{Observation, Tightening, tighten};
pub use trace::{
    NearMiss, Outcome, RuleLink, Stage, Step, StepStatus, Trace, limits_text, options_text, trace,
};
pub use view::{Placement, PolicyRule, PolicyView, Target};
