//! What an HTTP connection did, for the calls that change something.
//!
//! Two things the HTTP client does not tell have to be known there: whether
//! any byte of the request left this machine (until one has, the invocation
//! can still be handed back), and the words the server wrote after the
//! status, which the TypeScript shows (`res.statusText`; nginx says "Service
//! Temporarily Unavailable" where the standard has "Service Unavailable").
//! `Watch` stands between the client and the connection and notes both.

use std::sync::{Arc, Mutex, MutexGuard};

use ureq::unversioned::transport::{Buffers, ConnectionDetails, Connector, NextTimeout, Transport};
use ureq::Error;

/// What was seen of the request made last.
#[derive(Debug, Default)]
pub struct Seen {
    /// The client began to send.
    pub sent: bool,
    /// The first line of the answer, as far as it has arrived.
    line: Vec<u8>,
    line_ended: bool,
}

/// More than any status line; what is longer is cut off.
const MAX_LINE: usize = 4096;

impl Seen {
    fn read(&mut self, input: &[u8]) {
        if self.line_ended {
            return;
        }
        // The client keeps what it could not use yet at the front of its
        // buffer, so the first line is always seen from its start.
        let end = input.iter().position(|b| *b == b'\n');
        self.line_ended = end.is_some() || input.len() > MAX_LINE;
        self.line = input[..end.unwrap_or(input.len()).min(MAX_LINE)].to_vec();
    }

    /// Any part of an answer has arrived.
    pub fn answered(&self) -> bool {
        !self.line.is_empty() || self.line_ended
    }

    /// `res.statusText`: what follows `HTTP/1.1 503 `.
    pub fn reason(&self) -> String {
        let line: String = self.line.iter().map(|b| *b as char).collect();
        line.trim_end_matches('\r').splitn(3, ' ').nth(2).unwrap_or("").trim().to_string()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Watch(Arc<Mutex<Seen>>);

impl Watch {
    pub fn seen(&self) -> MutexGuard<'_, Seen> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl<In: Transport> Connector<In> for Watch {
    type Out = Watched<In>;

    fn connect(&self, _details: &ConnectionDetails, chained: Option<In>) -> Result<Option<Self::Out>, Error> {
        Ok(chained.map(|inner| Watched { inner, watch: self.clone() }))
    }
}

#[derive(Debug)]
pub struct Watched<T> {
    inner: T,
    watch: Watch,
}

impl<T: Transport> Transport for Watched<T> {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), Error> {
        // Before the attempt: how much of a failed one arrived is unknown.
        crate::mcp::commit();
        self.watch.seen().sent = true;
        self.inner.transmit_output(amount, timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, Error> {
        let progress = self.inner.await_input(timeout)?;
        self.watch.seen().read(self.inner.buffers().input());
        Ok(progress)
    }

    fn is_open(&mut self) -> bool {
        self.inner.is_open()
    }

    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_after_the_status() {
        for (line, reason) in [
            ("HTTP/1.1 503 Service Temporarily Unavailable\r\nServer: nginx\r\n", "Service Temporarily Unavailable"),
            ("HTTP/1.1 403 Forbidden\r\n", "Forbidden"),
            ("HTTP/1.1 403 \r\n", ""),
            ("HTTP/1.1 403\r\n", ""),
        ] {
            let mut seen = Seen::default();
            // In two pieces, as a connection may bring it.
            seen.read(&line.as_bytes()[..9]);
            seen.read(line.as_bytes());
            seen.read(b"HTTP/1.1 200 not the first line\r\n");
            assert!(seen.answered());
            assert_eq!(seen.reason(), reason, "{line:?}");
        }
        assert!(!Seen::default().answered());
    }
}
