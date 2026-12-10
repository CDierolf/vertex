//! Pure ELF64 executable writer for the Linux x86-64 bootstrap (VTX-005),
//! and [`executable`], which makes the whole executable of a verified
//! program (VTX-009).
//!
//! One read/execute load segment contains the ELF headers and code.
//! PT_GNU_STACK requests a read/write, non-executable stack. No section
//! table, dynamic linker, relocations or writable load segment are emitted.

#[cfg(all(test, unix))]
mod end_to_end;

use crate::codegen::x86_64::{CodegenError, generate};
use crate::ir::Verified;
use std::fmt;

/// Why a verified program has no executable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutableError {
    /// Code generation cannot encode the program.
    Code(CodegenError),
    /// The code does not fit the layout of the file.
    Layout(ElfError),
}

impl fmt::Display for ExecutableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code(error) => error.fmt(formatter),
            Self::Layout(ElfError::EntryOutsideCode) => {
                write!(formatter, "the entry point is outside the code")
            }
            Self::Layout(ElfError::LayoutOverflow) => {
                write!(
                    formatter,
                    "the code is too large for the executable's layout"
                )
            }
        }
    }
}

impl std::error::Error for ExecutableError {}

/// The bytes of a Linux x86-64 executable that runs `program`: its
/// generated code ([`generate`]) after the headers of
/// [`write_executable`]. It touches no file; the caller writes the bytes.
/// The same program gives the same bytes.
///
/// # Errors
/// [`ExecutableError`] when the program is too large to encode.
pub fn executable(program: Verified<'_>) -> Result<Vec<u8>, ExecutableError> {
    let code = generate(program).map_err(ExecutableError::Code)?;
    write_executable(&code.bytes, code.entry).map_err(ExecutableError::Layout)
}

/// Virtual address of the first byte in the fixed-address executable.
pub const BASE_ADDRESS: u64 = 0x0040_0000;
/// The code immediately follows the ELF header and two program headers.
pub const CODE_OFFSET: usize = 64 + 2 * 56;
const PAGE_SIZE: u64 = 4096;

/// An ELF layout failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElfError {
    /// Entry offset is not within the supplied code (including empty code).
    EntryOutsideCode,
    /// File size or address arithmetic exceeded the supported range.
    LayoutOverflow,
}

/// Wrap machine code in a static ELF64 executable.
///
/// `entry_offset` is relative to the first byte of `code`, not the file.
/// The caller supplies code with an entry point compliant with the Vertex
/// ABI. This function does not validate instruction semantics or write files.
///
/// # Errors
/// Rejects empty code, out-of-bounds entry offsets and layout overflow.
pub fn write_executable(code: &[u8], entry_offset: usize) -> Result<Vec<u8>, ElfError> {
    if entry_offset >= code.len() {
        return Err(ElfError::EntryOutsideCode);
    }
    let file_size = CODE_OFFSET
        .checked_add(code.len())
        .ok_or(ElfError::LayoutOverflow)?;
    let file_size_u64 = u64::try_from(file_size).map_err(|_| ElfError::LayoutOverflow)?;
    BASE_ADDRESS
        .checked_add(file_size_u64)
        .ok_or(ElfError::LayoutOverflow)?;
    let entry_file_offset = CODE_OFFSET
        .checked_add(entry_offset)
        .ok_or(ElfError::LayoutOverflow)?;
    let entry = BASE_ADDRESS
        .checked_add(u64::try_from(entry_file_offset).map_err(|_| ElfError::LayoutOverflow)?)
        .ok_or(ElfError::LayoutOverflow)?;

    let mut out = Vec::new();
    out.try_reserve_exact(file_size)
        .map_err(|_| ElfError::LayoutOverflow)?;
    // e_ident: ELF magic, ELFCLASS64, ELFDATA2LSB, EV_CURRENT, System V ABI.
    out.extend([0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    u16le(&mut out, 2); // ET_EXEC
    u16le(&mut out, 62); // EM_X86_64
    u32le(&mut out, 1); // EV_CURRENT
    u64le(&mut out, entry);
    u64le(&mut out, 64); // e_phoff
    u64le(&mut out, 0); // e_shoff
    u32le(&mut out, 0); // e_flags
    u16le(&mut out, 64); // e_ehsize
    u16le(&mut out, 56); // e_phentsize
    u16le(&mut out, 2); // e_phnum
    u16le(&mut out, 0); // e_shentsize
    u16le(&mut out, 0); // e_shnum
    u16le(&mut out, 0); // e_shstrndx

    // PT_LOAD, PF_R | PF_X, file offset zero. Header and code are mapped.
    u32le(&mut out, 1);
    u32le(&mut out, 5);
    u64le(&mut out, 0);
    u64le(&mut out, BASE_ADDRESS);
    u64le(&mut out, BASE_ADDRESS);
    u64le(&mut out, file_size_u64);
    u64le(&mut out, file_size_u64);
    u64le(&mut out, PAGE_SIZE);

    // PT_GNU_STACK, PF_R | PF_W and no PF_X.
    u32le(&mut out, 0x6474_e551);
    u32le(&mut out, 6);
    for _ in 0..5 {
        u64le(&mut out, 0);
    }
    u64le(&mut out, 16);

    debug_assert_eq!(out.len(), CODE_OFFSET);
    out.extend_from_slice(code);
    debug_assert_eq!(out.len(), file_size);
    Ok(out)
}

fn u16le(out: &mut Vec<u8>, value: u16) {
    out.extend(value.to_le_bytes());
}

fn u32le(out: &mut Vec<u8>, value: u32) {
    out.extend(value.to_le_bytes());
}

fn u64le(out: &mut Vec<u8>, value: u64) {
    out.extend(value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::x86_64::{Encoder, Reg};

    fn read16(bytes: &[u8], offset: usize) -> u16 {
        u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
    }

    fn read32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    }

    fn read64(bytes: &[u8], offset: usize) -> u64 {
        u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
    }

    #[test]
    fn elf_headers_segments_and_entry() {
        let code = [0x90, 0xc3];
        let image = write_executable(&code, 1).unwrap();
        assert_eq!(&image[..7], b"\x7fELF\x02\x01\x01");
        assert_eq!(read16(&image, 16), 2);
        assert_eq!(read16(&image, 18), 62);
        assert_eq!(read32(&image, 20), 1);
        assert_eq!(read64(&image, 24), 0x4000b1);
        assert_eq!(read64(&image, 32), 64);
        assert_eq!(read64(&image, 40), 0);
        assert_eq!(read16(&image, 52), 64);
        assert_eq!(read16(&image, 54), 56);
        assert_eq!(read16(&image, 56), 2);
        assert_eq!(read16(&image, 60), 0);
        assert_eq!(read32(&image, 64), 1);
        assert_eq!(read32(&image, 68), 5);
        assert_eq!(read64(&image, 72), 0);
        assert_eq!(read64(&image, 80), BASE_ADDRESS);
        assert_eq!(read64(&image, 96), 178);
        assert_eq!(read64(&image, 104), 178);
        assert_eq!(read64(&image, 112), PAGE_SIZE);
        assert_eq!(read32(&image, 120), 0x6474_e551);
        assert_eq!(read32(&image, 124), 6);
        assert_eq!(read64(&image, 168), 16);
        assert_eq!(&image[CODE_OFFSET..], &code);
        assert_eq!(image, write_executable(&code, 1).unwrap());
    }

    #[test]
    fn entry_bounds_are_enforced() {
        assert_eq!(write_executable(&[], 0), Err(ElfError::EntryOutsideCode));
        assert_eq!(
            write_executable(&[0xc3], 1),
            Err(ElfError::EntryOutsideCode)
        );
        assert_eq!(
            write_executable(&[0xc3], usize::MAX),
            Err(ElfError::EntryOutsideCode)
        );
    }

    fn smoke_image() -> Vec<u8> {
        let mut e = Encoder::new();
        let main = e.label();
        e.align_stack();
        e.call(main).unwrap();
        e.mov(Reg::Rdi, Reg::Rax);
        e.mov_imm64(Reg::Rax, 231);
        e.syscall();
        e.bind(main).unwrap();
        e.mov_imm64(Reg::Rax, 120);
        e.ret();
        write_executable(&e.finish().unwrap(), 0).unwrap()
    }

    #[test]
    fn smoke_image_is_deterministic() {
        assert_eq!(smoke_image(), smoke_image());
    }

    #[test]
    #[cfg_attr(
        not(all(target_os = "linux", target_arch = "x86_64")),
        ignore = "requires Linux x86-64 to execute the emitted ELF"
    )]
    fn native_smoke_returns_120() {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            use std::fs::{self, OpenOptions};
            use std::io::Write;
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            use std::process::Command;

            // create_new refuses an existing file or symlink. Remove only
            // the file that this test created, even when execution fails.
            let path =
                std::env::temp_dir().join(format!("vertex-vtx005-smoke-{}", std::process::id()));
            struct Cleanup(std::path::PathBuf);
            impl Drop for Cleanup {
                fn drop(&mut self) {
                    let _ = fs::remove_file(&self.0);
                }
            }
            let image = smoke_image();
            // A child that another test thread forked while the file is open
            // for writing would keep a copy of the descriptor until its own
            // exec, and the exec below would be refused with ETXTBSY. So no
            // thread forks from the open to the close (VTX-022).
            let _cleanup = super::end_to_end::without_forks(|| {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o700)
                    .open(&path)
                    .unwrap();
                let cleanup = Cleanup(path.clone());
                file.write_all(&image).unwrap();
                file.set_permissions(fs::Permissions::from_mode(0o700))
                    .unwrap();
                drop(file);
                cleanup
            });
            // Not while another test makes a pipe without a reader.
            let output = super::end_to_end::forking(|| Command::new(&path).output()).unwrap();
            assert_eq!(output.status.code(), Some(120));
            assert!(output.stdout.is_empty());
            assert!(output.stderr.is_empty());
        }
    }
}
