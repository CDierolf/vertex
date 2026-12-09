//! Checker: names, scopes, types, returns and the entry point.
//!
//! Owner: VTX-007. Specification section 4; ADR-0004.
//!
//! Input: a [syntax tree](crate::ast).
//! Output: the checked program, in which every expression has a type and
//! every name refers to its declaration; or diagnostics.
//!
//! This stage is the checking phase of specification section 6.2 and reports
//! every kind that the earlier phases do not.
//!
//! Its output is what [`ir`](crate::ir) lowers. The form of that output is an
//! interface between VTX-007 and VTX-008, which have different owners.
