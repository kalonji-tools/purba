use std::io::{self, Read, Write};

use purba_reporting::Report;

/// A text that each read cuts after `length` bytes, and whose first read a signal interrupts.
struct Cut<'a> {
    text: &'a [u8],
    length: usize,
    interrupted: bool,
}

impl Read for Cut<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        let length = self.length.min(self.text.len()).min(into.len());
        into[..length].copy_from_slice(&self.text[..length]);
        self.text = &self.text[length..];
        Ok(length)
    }
}

/// A text that nothing may read.
struct Unread;

impl Read for Unread {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        panic!("purba read a text that it hides")
    }
}

/// What the report prints as `write` hands it a text.
fn printed(write: impl FnOnce(&mut Report<&mut Vec<u8>>)) -> Vec<u8> {
    let mut out = Vec::new();
    write(&mut Report::new(&mut out));
    out
}

/// What prints for `text` under the line of a module, where each read cuts it after `cut` bytes.
fn under(text: &[u8], cut: usize) -> Vec<u8> {
    let text = Cut {
        text,
        length: cut,
        interrupted: false,
    };
    printed(|report| {
        report
            .load_wrote(text, true, false)
            .expect("a Vec takes every write");
    })
}

#[test]
fn a_text_is_set_in_wherever_a_read_cuts_it() {
    for (text, shown) in [
        ("one\ntwo\n", "      one\n      two\n"),
        ("no newline", "      no newline\n"),
        ("\n\nafter two\n", "      \n      \n      after two\n"),
        (
            "row 1\rrow 2\r\nend\n",
            "      row 1\r      row 2\r\n      end\n",
        ),
        ("\x1b[31mred\n", "      \x1b[31mred\x1b[0m\n"),
        ("\x1b[31mred", "      \x1b[31mred\x1b[0m\n"),
        ("row 1\rrow 2\r", "      row 1\r      row 2\r\n"),
    ] {
        for cut in 1..=text.len() {
            assert_eq!(
                String::from_utf8_lossy(&under(text.as_bytes(), cut)),
                format!("    wrote:\n{shown}"),
                "{text:?}, cut after {cut} bytes"
            );
        }
    }
}

#[test]
fn a_text_larger_than_each_read_prints_whole() {
    let text = "a line\n".repeat(20_000);

    let shown = under(text.as_bytes(), usize::MAX);

    assert!(
        shown == format!("    wrote:\n{}", "      a line\n".repeat(20_000)).as_bytes(),
        "each line prints once, after six spaces"
    );
}

#[test]
fn a_text_that_shows_with_no_line_above_it_prints_as_it_is_and_ends_its_colour() {
    for (text, printed_text) in [
        ("row 1\rrow 2\nno newline", "row 1\rrow 2\nno newline\n"),
        ("\x1b[31mred\n", "\x1b[31mred\x1b[0m\n"),
    ] {
        let shown = printed(|report| {
            report
                .load_wrote(text.as_bytes(), false, true)
                .expect("a Vec takes every write");
        });

        assert_eq!(
            String::from_utf8_lossy(&shown),
            printed_text,
            "no `wrote:` and no spaces"
        );
    }
}

#[test]
fn a_text_that_purba_hides_is_never_read() {
    let shown = printed(|report| {
        report
            .wrote(Unread, false)
            .expect("nothing writes for a hidden text");
        report
            .load_wrote(Unread, false, false)
            .expect("nothing writes for a hidden text");
    });

    assert_eq!(shown, b"", "a hidden text prints nothing");
}

#[test]
fn passed_output_shows_the_text_of_a_case_that_purba_would_hide() {
    let shown = printed(|report| {
        report.show_hidden(true);
        report
            .wrote(b"of the pass\n".as_slice(), false)
            .expect("a Vec takes every write");
    });

    assert_eq!(
        String::from_utf8_lossy(&shown),
        "    wrote:\n      of the pass\n",
        "the text stands below `wrote:`"
    );
}

/// Takes the first `takes` bytes, and refuses each write after them.
struct Full {
    takes: usize,
}

impl Write for Full {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.takes == 0 {
            return Err(io::Error::other("no space left"));
        }
        let length = bytes.len().min(self.takes);
        self.takes -= length;
        Ok(length)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_refused_write_of_a_text_gives_the_error_and_the_code_of_a_refused_line() {
    for takes in [0, 4, 20] {
        let refused = Report::new(Full { takes })
            .load_wrote(b"one\ntwo\nthree\n".as_slice(), true, false)
            .expect_err("the writer is full");

        assert_eq!(
            (refused.error.to_string(), refused.code),
            ("no space left".to_owned(), 3),
            "full after {takes} bytes"
        );
    }
}
