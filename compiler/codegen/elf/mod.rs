//! ELF64 writer.
//!
//! Owner: VTX-005. `docs/architecture/compiler.md`: "x86-64 and ELF", and the
//! fourth item of "Bootstrap implementation contract".
//!
//! Input: the machine code of a program and the location of its entry code.
//! Output: the bytes of a complete static executable for Linux x86-64.
//!
//! The command-line tool writes those bytes to disk (specification section
//! 6.1); this module opens no file.
