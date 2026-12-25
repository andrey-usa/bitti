//! Printing for a reader that may have seen enough. `bitti run tests | head`
//! closes the pipe after ten lines, and the standard `println!` panics then:
//! no report, the app server left running, exit 101. With these, which take
//! its place in the whole program, the run goes on to its end.

use std::fmt::Arguments;
use std::io::{ErrorKind, Write};

/// Any other failure still stops the run: results sent to a file must not
/// go missing in silence when its disk is full.
pub fn write(mut to: impl Write, text: Arguments<'_>, end: &str) {
    if let Err(e) = to.write_fmt(text).and_then(|()| to.write_all(end.as_bytes())) {
        assert!(e.kind() == ErrorKind::BrokenPipe, "could not write the output: {e}");
    }
}

macro_rules! print {
    ($($t:tt)*) => { $crate::say::write(std::io::stdout().lock(), format_args!($($t)*), "") };
}

macro_rules! println {
    ($($t:tt)*) => { $crate::say::write(std::io::stdout().lock(), format_args!($($t)*), "\n") };
}

macro_rules! eprint {
    ($($t:tt)*) => { $crate::say::write(std::io::stderr().lock(), format_args!($($t)*), "") };
}

macro_rules! eprintln {
    ($($t:tt)*) => { $crate::say::write(std::io::stderr().lock(), format_args!($($t)*), "\n") };
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fails(ErrorKind);

    impl Write for Fails {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_reader_that_left_is_no_failure_and_a_full_disk_is() {
        let mut said = Vec::new();
        write(&mut said, format_args!("{} passed", 3), "\n");
        assert_eq!(said, b"3 passed\n");
        write(Fails(ErrorKind::BrokenPipe), format_args!("3 passed"), "\n");
        let full = std::panic::catch_unwind(|| write(Fails(ErrorKind::StorageFull), format_args!("3 passed"), "\n"));
        assert!(full.is_err());
    }
}
