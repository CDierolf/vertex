//! The executable of the factorial example, read back field by field
//! against `docs/architecture/compiler.md` ("x86-64 and ELF" and the
//! fourth item of "Bootstrap implementation contract"), and built twice.

use super::{built, lowered};
use crate::codegen::elf::{BASE_ADDRESS, CODE_OFFSET, executable};
use crate::codegen::x86_64::generate;
use crate::ir::verify;

const FACTORIAL: &str = include_str!("../../../../examples/factorial.vtx");

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn u64_at(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

#[test]
fn every_header_field_of_the_factorial_executable() {
    let image = built(FACTORIAL);
    let length = u64::try_from(image.len()).unwrap();
    // e_ident: magic, ELFCLASS64, ELFDATA2LSB, EV_CURRENT, ELFOSABI_NONE,
    // ABI version 0, seven bytes of padding.
    assert_eq!(
        &image[..16],
        b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00"
    );
    assert_eq!(u16_at(&image, 16), 2, "e_type ET_EXEC");
    assert_eq!(u16_at(&image, 18), 62, "e_machine EM_X86_64");
    assert_eq!(u32_at(&image, 20), 1, "e_version");
    let entry = u64_at(&image, 24);
    assert_eq!(u64_at(&image, 32), 64, "e_phoff");
    assert_eq!(u64_at(&image, 40), 0, "e_shoff: no section table");
    assert_eq!(u32_at(&image, 48), 0, "e_flags");
    assert_eq!(u16_at(&image, 52), 64, "e_ehsize");
    assert_eq!(u16_at(&image, 54), 56, "e_phentsize");
    assert_eq!(u16_at(&image, 56), 2, "e_phnum");
    assert_eq!(u16_at(&image, 58), 0, "e_shentsize");
    assert_eq!(u16_at(&image, 60), 0, "e_shnum");
    assert_eq!(u16_at(&image, 62), 0, "e_shstrndx");

    // The program headers: one PT_LOAD, then PT_GNU_STACK; no PT_INTERP
    // (3) and no PT_DYNAMIC (2).
    let load = 64;
    assert_eq!(u32_at(&image, load), 1, "PT_LOAD");
    assert_eq!(u32_at(&image, load + 4), 5, "PF_R | PF_X, not writable");
    assert_eq!(u64_at(&image, load + 8), 0, "p_offset: from the first byte");
    assert_eq!(u64_at(&image, load + 16), 0x40_0000, "p_vaddr");
    assert_eq!(u64_at(&image, load + 24), 0x40_0000, "p_paddr");
    assert_eq!(
        u64_at(&image, load + 32),
        length,
        "p_filesz: the whole file"
    );
    assert_eq!(u64_at(&image, load + 40), length, "p_memsz");
    assert_eq!(u64_at(&image, load + 48), 4096, "p_align");
    let stack = 64 + 56;
    assert_eq!(u32_at(&image, stack), 0x6474_e551, "PT_GNU_STACK");
    assert_eq!(u32_at(&image, stack + 4), 6, "PF_R | PF_W, not executable");
    for field in 0..5 {
        assert_eq!(u64_at(&image, stack + 8 + 8 * field), 0);
    }
    assert_eq!(u64_at(&image, stack + 48), 16);

    // The entry is the start code, inside the executable segment.
    assert_eq!(BASE_ADDRESS, 0x40_0000);
    assert_eq!(CODE_OFFSET, 176);
    assert_eq!(entry, 0x40_00b0);
    assert!((0x40_0000..0x40_0000 + length).contains(&entry));
    let start = usize::try_from(entry - 0x40_0000).unwrap();
    assert_eq!(&image[start..start + 5], [0x48, 0x83, 0xe4, 0xf0, 0xe8]);
}

#[test]
fn the_image_is_the_header_followed_by_the_generated_code() {
    let program = lowered(FACTORIAL);
    let code = generate(verify(&program).unwrap()).unwrap();
    let image = executable(verify(&program).unwrap()).unwrap();
    assert_eq!(&image[CODE_OFFSET..], code.bytes);
    assert_eq!(
        u64_at(&image, 24),
        0x40_00b0 + u64::try_from(code.entry).unwrap()
    );
}

#[test]
fn the_same_source_gives_the_same_bytes() {
    let first = built(FACTORIAL);
    let second = built(FACTORIAL);
    assert_eq!(first, second);
    let program = lowered(FACTORIAL);
    let verified = verify(&program).unwrap();
    assert_eq!(executable(verified).unwrap(), executable(verified).unwrap());
    assert_eq!(first, executable(verified).unwrap());
}
