//! Buffered standard output that keeps its order with everything else find
//! writes or runs.
//!
//! Standard output is only flushed when its buffer is full, so whatever can be
//! seen along with it has to flush it first: messages (through [`stderr`]) and
//! commands and prompts (through [`flush_stdout`]).

use std::cell::RefCell;
use std::io::{self, BufWriter, IsTerminal, Stderr, Stdout, Write};
use std::rc::Rc;

thread_local! {
    static STDOUT: Rc<RefCell<BufWriter<Stdout>>> = {
        let stdout = io::stdout();
        let buffered = if stdout.is_terminal() {
            // Leave it to the line buffering of `Stdout`.
            BufWriter::with_capacity(0, stdout)
        } else {
            BufWriter::new(stdout)
        };
        Rc::new(RefCell::new(buffered))
    };
}

/// The buffered standard output of this thread.
pub(super) fn stdout() -> Rc<RefCell<dyn Write>> {
    STDOUT.with(|stdout| Rc::clone(stdout) as Rc<RefCell<dyn Write>>)
}

/// Writes out what is buffered. Data that can't be written stays in the buffer,
/// so the error comes up again in the final flush, which reports it.
pub(super) fn flush_stdout() {
    STDOUT.with(|stdout| {
        // An action that is writing to it flushes it itself before a message.
        if let Ok(mut stdout) = stdout.try_borrow_mut() {
            let _ = stdout.flush();
        }
    });
}

/// Standard error, after flushing standard output.
pub(super) fn stderr() -> Stderr {
    flush_stdout();
    io::stderr()
}
