//! Native code generation for Linux x86-64.
//!
//! Both modules produce bytes in memory and touch no file
//! (`docs/architecture/compiler.md`, "Bootstrap implementation contract").
//!
//! This file only declares the two modules and belongs to VTX-003. VTX-005
//! and VTX-009 work inside the module directories.

pub mod elf;
pub mod x86_64;
