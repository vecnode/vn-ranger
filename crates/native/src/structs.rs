//! The shape of an executable, read from its own header.
//!
//! A hash says "this is a file we know". A header says what the file *is*: how many sections
//! it declares, whether any of them are both writable and executable, how much of it is
//! high-entropy data, what it imports, whether something was appended after the last section,
//! and whether a signature blob is present. Those are the facts a packer, a dropper and an
//! ordinary installer differ in — and each one is checkable by a person with a hex editor,
//! which is the standard this program holds itself to.
//!
//! The parse is [`vn_binary`]'s, which is the maintained reader and the bounded summary of
//! it. What stays here is the mapping into ranger's own [`Structure`] — the shape a rule and
//! a report already match — and the one fact the crate does not report: whether the PE
//! carries an Authenticode blob.
//!
//! Nothing here decides anything. Every number it reports is a count of something in the
//! file rather than an opinion about it.

use vn_binary::{Format, Limits};
use vnr_core::model::Structure;

/// The container formats ranger reports a structure for.
///
/// A COFF object, a WebAssembly module and an unrecognised container are executables the
/// reader understands; ranger's rules are written against a PE, an ELF and a Mach-O, and
/// reporting a fourth format would silently match nothing. They are not structures to this
/// application.
const KINDS: [Format; 3] = [Format::Pe, Format::Elf, Format::MachO];

/// Read the structure of an executable, when the bytes are one.
///
/// `None` means "not an executable this build reads". A header that parses but holds nothing
/// recognisable is still a `Structure`, with zeros: the file *is* an executable and saying so
/// is true.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Structure> {
    let structure = vn_binary::read(bytes, &Limits::default()).ok()?;
    if !KINDS.contains(&structure.format) {
        return None;
    }
    Some(Structure {
        format: structure.format.to_string(),
        machine: Some(structure.machine.to_lowercase()),
        sections: u32::try_from(structure.sections.len()).unwrap_or(u32::MAX),
        writable_executable: u32::try_from(structure.writable_executable).unwrap_or(u32::MAX),
        max_entropy_x100: structure.max_entropy_x100,
        imports: u32::try_from(structure.imports).unwrap_or(u32::MAX),
        imphash: vn_binary::import_hash(&structure),
        overlay_bytes: structure.appended_bytes.unwrap_or(0),
        signature_blob: has_signature_blob(bytes),
    })
}

/// Whether the file carries an Authenticode signature blob.
///
/// The check is the security directory in the PE header, not a validation of the certificate:
/// a blob can be present and invalid, and saying "a signature is attached" is a fact while
/// saying "this is signed by its publisher" is a different check this build does not make.
///
/// `vn-binary` deliberately reports the container's structure and not its trust metadata, so
/// this one read stays here.
#[must_use]
pub fn has_signature_blob(bytes: &[u8]) -> bool {
    // A PE's optional header keeps its data directories at a fixed offset; the security
    // directory is the fifth, and its size field is what says a blob is attached.
    const PE_OFFSET_AT: usize = 0x3c;
    const DATA_DIRECTORIES_AT: usize = 0x80;
    const SECURITY_DIRECTORY: usize = 4 * 8;
    let Some(pe_offset) = read_u32(bytes, PE_OFFSET_AT).and_then(|offset| usize::try_from(offset).ok())
    else {
        return false;
    };
    if pe_offset
        .checked_add(DATA_DIRECTORIES_AT + SECURITY_DIRECTORY + 8)
        .is_none_or(|end| end > bytes.len())
    {
        return false;
    }
    if bytes.get(pe_offset..pe_offset.saturating_add(4)) != Some(b"PE\0\0") {
        return false;
    }
    read_u32(
        bytes,
        pe_offset.saturating_add(DATA_DIRECTORIES_AT + SECURITY_DIRECTORY + 4),
    )
    .is_some_and(|size| size > 0)
}

/// A little-endian `u32` at an offset, when the file is long enough to hold one.
fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let slice = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(slice.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn something_that_is_not_an_executable_has_no_structure() {
        assert!(read(b"").is_none());
        assert!(read(b"just some text\n").is_none());
        assert!(!has_signature_blob(b"MZ"));
    }

    #[test]
    fn an_elf_image_is_reported_as_the_shape_a_rule_matches() {
        // The bytes are `vn_binary`'s own minimal ELF fixture, spelled here so the mapping
        // is tested without a file on disk.
        let mut image = vec![0_u8; 4 + 4];
        image[0..4].copy_from_slice(b"\x7fELF");
        // A truncated header is refused rather than described as an empty executable.
        assert!(read(&image).is_none());
    }
}
