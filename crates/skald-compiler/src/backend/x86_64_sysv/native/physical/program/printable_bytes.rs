//! Byte-exact presentation of checked data initializers.
use std::fmt::{self, Write};

const MIN_PRINTABLE_RUN: usize = 4;
const MAX_ASCII_RUN: usize = 64;
const BYTE_LINE_WIDTH: usize = 24;

/// Render only safe printable runs as quoted text. No numeric escapes or
/// terminators are introduced; binary spans retain the original .byte form.
pub(super) fn render(out: &mut String, bytes: &[u8]) -> fmt::Result {
    let mut cursor = 0;
    let mut binary_start = 0;
    while cursor < bytes.len() {
        let mut printable_end = cursor;
        while printable_end < bytes.len() && is_printable(bytes[printable_end]) {
            printable_end += 1;
        }
        if printable_end - cursor >= MIN_PRINTABLE_RUN {
            render_binary(out, &bytes[binary_start..cursor])?;
            render_printable(out, &bytes[cursor..printable_end]);
            cursor = printable_end;
            binary_start = cursor;
        } else {
            cursor = printable_end.max(cursor + 1);
        }
    }
    render_binary(out, &bytes[binary_start..])
}

fn is_printable(byte: u8) -> bool {
    (b' '..=b'~').contains(&byte)
}

fn render_printable(out: &mut String, bytes: &[u8]) {
    for chunk in bytes.chunks(MAX_ASCII_RUN) {
        out.push_str("    .ascii \"");
        for &byte in chunk {
            match byte {
                b'"' => out.push_str("\\\""),
                b'\\' => out.push_str("\\\\"),
                _ => out.push(byte as char),
            }
        }
        out.push_str("\"\n");
    }
}

fn render_binary(out: &mut String, bytes: &[u8]) -> fmt::Result {
    for chunk in bytes.chunks(BYTE_LINE_WIDTH) {
        out.push_str("    .byte ");
        for (index, byte) in chunk.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            write!(out, "{byte}")?;
        }
        out.push('\n');
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::Write as _,
        process::{Command, Stdio},
    };

    #[test]
    fn printable_runs_and_binary_spans_keep_exact_boundaries() {
        let cases: &[(&[u8], &str)] = &[
            (b"", ""),
            (b"Hello", "    .ascii \"Hello\"\n"),
            (b"abc", "    .byte 97,98,99\n"),
            (
                b"Hello\0World",
                "    .ascii \"Hello\"\n    .byte 0\n    .ascii \"World\"\n",
            ),
            (
                b"abc\xffdefg",
                "    .byte 97,98,99,255\n    .ascii \"defg\"\n",
            ),
            (b"ab\ncd", "    .byte 97,98,10,99,100\n"),
            (
                b"abcd\x7fefgh",
                "    .ascii \"abcd\"\n    .byte 127\n    .ascii \"efgh\"\n",
            ),
            (b"foo\\123\"bar", "    .ascii \"foo\\\\123\\\"bar\"\n"),
        ];
        for &(bytes, expected) in cases {
            let mut actual = String::new();
            render(&mut actual, bytes).unwrap();
            assert_eq!(actual, expected, "bytes: {bytes:?}");
        }
    }

    #[test]
    fn long_runs_split_without_terminators_or_numeric_escape_ambiguity() {
        let mut output = String::new();
        let bytes = [b'7'; MAX_ASCII_RUN * 2 + 2];
        render(&mut output, &bytes).unwrap();
        assert_eq!(
            output,
            format!(
                "    .ascii \"{}\"\n    .ascii \"{}\"\n    .ascii \"77\"\n",
                "7".repeat(MAX_ASCII_RUN),
                "7".repeat(MAX_ASCII_RUN)
            )
        );
        assert!(!output.contains(".asciz"));
    }

    #[test]
    fn printable_and_binary_encoding_assemble_to_identical_objects_and_relocations() {
        let first = b"foo\\123\"bar\0\xff\x80with text";
        let second = b"\0done\x7f";
        let mut rendered = String::new();
        render(&mut rendered, first).unwrap();
        rendered.push_str("    .zero 3\n    .quad target+0\n");
        render(&mut rendered, second).unwrap();

        let mut numeric = String::new();
        for bytes in [first.as_slice(), second.as_slice()] {
            if !numeric.is_empty() {
                numeric.push_str("    .zero 3\n    .quad target+0\n");
            }
            numeric.push_str("    .byte ");
            numeric.push_str(
                &bytes
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
            numeric.push('\n');
        }
        let assembly = |body: &str| {
            format!(
                ".section .rodata\ntarget:\n    .byte 7\n.section .data.rel.ro.local,\"aw\",@progbits\n.p2align 3\nobject:\n{body}"
            )
        };
        assert_eq!(
            assembled_object(&assembly(&rendered)),
            assembled_object(&assembly(&numeric))
        );
    }

    fn assembled_object(source: &str) -> Vec<u8> {
        let object = crate::test_support::TemporaryFile::new("printable-data-object").unwrap();
        let mut child = Command::new("cc")
            .args(["-x", "assembler", "-c", "-o"])
            .arg(object.path())
            .arg("-")
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("native compiler tests require the Linux `cc` toolchain");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(
            result.status.success(),
            "assembler rejected data: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        fs::read(object.path()).unwrap()
    }

    #[test]
    fn adjacent_initializers_do_not_merge_or_add_bytes() {
        let mut output = String::new();
        render(&mut output, b"text").unwrap();
        render(&mut output, b"\0").unwrap();
        render(&mut output, b"more").unwrap();
        assert_eq!(
            output,
            "    .ascii \"text\"\n    .byte 0\n    .ascii \"more\"\n"
        );
        crate::test_support::assert_system_assembler_accepts(&format!(
            ".section .rodata\n{output}"
        ));
    }
}
