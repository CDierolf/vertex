//! ELF64 writer.
//!
//! Owners: VTX-005 for the writer; VTX-009 may extend it when it connects code
//! generation. `docs/architecture/compiler.md`: "x86-64 and ELF", and the
//! fourth item of "Bootstrap implementation contract".
//!
//! Input: the machine code of a program and the location of its entry code.
//! Output: the bytes of a complete static executable for Linux x86-64.
//!
//! The command-line tool writes those bytes to disk (specification section
//! 6.1); this module opens no file.
