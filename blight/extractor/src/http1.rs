//! Bounded HTTP/1.1 response framing for Blight's pinned TLS transport.
use std::io::{self, BufRead, Read, Write};

const LINE_LIMIT: usize = 8192;
const TRAILER_LIMIT: usize = 65536;
const BUFFER_SIZE: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpVersion {
    Http10,
    Http11,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponseHead {
    pub version: HttpVersion,
    pub status: u16,
    pub reason: String,
    pub headers: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpResponseSummary {
    pub body_bytes: u64,
}

/// Parses a bounded response head and streams decoded body bytes into sink.
/// Ambiguous framing, duplicate framing fields, and unsupported transfer codings fail closed.
pub fn read_response<R: BufRead, W: Write>(
    reader: &mut R,
    sink: &mut W,
    max_header_bytes: usize,
    max_body_bytes: u64,
) -> io::Result<(HttpResponseHead, HttpResponseSummary)> {
    if max_header_bytes == 0 {
        return Err(input_error("header limit must be non-zero"));
    }
    let mut used = 0usize;
    let status_line = line(reader, LINE_LIMIT, &mut used, max_header_bytes)?
        .ok_or_else(|| data_error("missing status line"))?;
    let (version, status, reason) = status_line_parse(&status_line)?;
    let mut headers = Vec::new();
    loop {
        let raw = line(reader, LINE_LIMIT, &mut used, max_header_bytes)?
            .ok_or_else(|| data_error("truncated response headers"))?;
        if raw.is_empty() {
            break;
        }
        if raw
            .first()
            .is_some_and(|byte| *byte == b' ' || *byte == b'\t')
        {
            return Err(data_error("obsolete folded header"));
        }
        headers.push(header(&raw)?);
    }
    let lengths: Vec<_> = headers
        .iter()
        .filter(|(n, _)| n == "content-length")
        .collect();
    let codings: Vec<_> = headers
        .iter()
        .filter(|(n, _)| n == "transfer-encoding")
        .collect();
    if lengths.len() > 1 || codings.len() > 1 {
        return Err(data_error("duplicate framing header"));
    }
    if !lengths.is_empty() && !codings.is_empty() {
        return Err(data_error("both Transfer-Encoding and Content-Length"));
    }

    let body_bytes = if (100..200).contains(&status) || status == 204 || status == 304 {
        0
    } else if let Some((_, coding)) = codings.first() {
        if !coding.eq_ignore_ascii_case("chunked") {
            return Err(data_error("unsupported transfer coding"));
        }
        chunked(reader, sink, max_body_bytes)?
    } else if let Some((_, value)) = lengths.first() {
        let length = content_length(value)?;
        if length > max_body_bytes {
            return Err(data_error("response body exceeds limit"));
        }
        exact(reader, sink, length)?
    } else {
        until_eof(reader, sink, max_body_bytes)?
    };
    Ok((
        HttpResponseHead {
            version,
            status,
            reason,
            headers,
        },
        HttpResponseSummary { body_bytes },
    ))
}

fn line<R: Read>(
    r: &mut R,
    line_max: usize,
    used: &mut usize,
    total_max: usize,
) -> io::Result<Option<Vec<u8>>> {
    let mut out = Vec::new();
    loop {
        let mut b = [0u8; 1];
        match r.read(&mut b)? {
            0 if out.is_empty() => return Ok(None),
            0 => return Err(data_error("truncated HTTP line")),
            _ => {}
        }
        *used = used
            .checked_add(1)
            .ok_or_else(|| data_error("header counter overflow"))?;
        if *used > total_max {
            return Err(data_error("HTTP headers exceed limit"));
        }
        out.push(b[0]);
        if out.len() > line_max {
            return Err(data_error("HTTP line exceeds limit"));
        }
        if b[0] == b'\n' {
            if out.len() < 2 || out[out.len() - 2] != b'\r' {
                return Err(data_error("HTTP line requires CRLF"));
            }
            out.truncate(out.len() - 2);
            return Ok(Some(out));
        }
    }
}

fn status_line_parse(raw: &[u8]) -> io::Result<(HttpVersion, u16, String)> {
    let s = std::str::from_utf8(raw).map_err(|_| data_error("invalid status encoding"))?;
    let mut p = s.splitn(3, ' ');
    let version = match p.next() {
        Some("HTTP/1.0") => HttpVersion::Http10,
        Some("HTTP/1.1") => HttpVersion::Http11,
        _ => return Err(data_error("unsupported HTTP version")),
    };
    let code = p.next().ok_or_else(|| data_error("missing status code"))?;
    if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(data_error("invalid status code"));
    }
    let status = code
        .parse::<u16>()
        .map_err(|_| data_error("invalid status code"))?;
    if !(100..=599).contains(&status) {
        return Err(data_error("status outside valid range"));
    }
    let reason = p.next().unwrap_or_default().to_owned();
    if reason.bytes().any(|b| b.is_ascii_control() && b != b'\t') {
        return Err(data_error("control in reason phrase"));
    }
    Ok((version, status, reason))
}

fn header(raw: &[u8]) -> io::Result<(String, String)> {
    let i = raw
        .iter()
        .position(|b| *b == b':')
        .ok_or_else(|| data_error("header missing colon"))?;
    let name = &raw[..i];
    if name.is_empty() || !name.iter().copied().all(token) {
        return Err(data_error("invalid header name"));
    }
    let value = &raw[i + 1..];
    if value.iter().any(|b| (*b < 32 && *b != b'\t') || *b == 127) {
        return Err(data_error("control in header value"));
    }
    let name = std::str::from_utf8(name)
        .map_err(|_| data_error("invalid header name"))?
        .to_ascii_lowercase();
    let value = std::str::from_utf8(value)
        .map_err(|_| data_error("invalid header value"))?
        .trim()
        .to_owned();
    Ok((name, value))
}

fn token(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            33 | 35 | 36 | 37 | 38 | 39 | 42 | 43 | 45 | 46 | 94 | 95 | 96 | 124 | 126
        )
}

fn content_length(s: &str) -> io::Result<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(data_error("invalid Content-Length"));
    }
    s.parse().map_err(|_| data_error("Content-Length overflow"))
}

fn exact<R: Read, W: Write>(r: &mut R, w: &mut W, mut left: u64) -> io::Result<u64> {
    let total = left;
    let mut buf = [0u8; BUFFER_SIZE];
    while left > 0 {
        let n = left.min(BUFFER_SIZE as u64) as usize;
        r.read_exact(&mut buf[..n])?;
        w.write_all(&buf[..n])?;
        left -= n as u64;
    }
    Ok(total)
}

fn until_eof<R: Read, W: Write>(r: &mut R, w: &mut W, max: u64) -> io::Result<u64> {
    let mut total = 0u64;
    let mut buf = [0u8; BUFFER_SIZE];
    loop {
        let allowance = max.saturating_sub(total);
        let nmax = ((allowance.min(BUFFER_SIZE as u64) as usize) + 1).min(BUFFER_SIZE);
        let n = r.read(&mut buf[..nmax])?;
        if n == 0 {
            return Ok(total);
        }
        total = total
            .checked_add(n as u64)
            .ok_or_else(|| data_error("body counter overflow"))?;
        if total > max {
            return Err(data_error("response body exceeds limit"));
        }
        w.write_all(&buf[..n])?;
    }
}

fn chunked<R: BufRead, W: Write>(r: &mut R, w: &mut W, max: u64) -> io::Result<u64> {
    let mut total = 0u64;
    loop {
        let mut used = 0usize;
        let raw = line(r, LINE_LIMIT, &mut used, LINE_LIMIT)?
            .ok_or_else(|| data_error("truncated chunk size"))?;
        let size_raw = raw.split(|b| *b == b';').next().unwrap_or_default();
        if size_raw.is_empty() || !size_raw.iter().all(u8::is_ascii_hexdigit) {
            return Err(data_error("invalid chunk size"));
        }
        if raw.iter().any(|b| *b < 32 || *b == 127) {
            return Err(data_error("control in chunk extension"));
        }
        let size_text =
            std::str::from_utf8(size_raw).map_err(|_| data_error("invalid chunk size"))?;
        let size =
            u64::from_str_radix(size_text, 16).map_err(|_| data_error("chunk size overflow"))?;
        if size == 0 {
            trailers(r)?;
            return Ok(total);
        }
        total = total
            .checked_add(size)
            .ok_or_else(|| data_error("chunked body counter overflow"))?;
        if total > max {
            return Err(data_error("response body exceeds limit"));
        }
        exact(r, w, size)?;
        let mut ending = [0u8; 2];
        r.read_exact(&mut ending)?;
        if ending != *b"\r\n" {
            return Err(data_error("chunk data lacks CRLF"));
        }
    }
}

fn trailers<R: BufRead>(r: &mut R) -> io::Result<()> {
    let mut used = 0usize;
    loop {
        let raw = line(r, LINE_LIMIT, &mut used, TRAILER_LIMIT)?
            .ok_or_else(|| data_error("truncated trailers"))?;
        if raw.is_empty() {
            return Ok(());
        }
        let (name, _) = header(&raw)?;
        if name == "content-length" || name == "transfer-encoding" {
            return Err(data_error("trailer redefines framing"));
        }
    }
}

fn data_error(s: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, s)
}
fn input_error(s: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn parse(raw: &[u8], max: u64) -> io::Result<(HttpResponseHead, Vec<u8>, HttpResponseSummary)> {
        let mut reader = Cursor::new(raw);
        let mut body = Vec::new();
        let (head, summary) = read_response(&mut reader, &mut body, 16384, max)?;
        Ok((head, body, summary))
    }

    #[test]
    fn streams_content_length_body() {
        let (head, body, summary) =
            parse(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello", 5).unwrap();
        assert_eq!(head.status, 200);
        assert_eq!(body, b"hello");
        assert_eq!(summary.body_bytes, 5);
    }

    #[test]
    fn decodes_chunked_body_and_trailers() {
        let (_, body, summary) = parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nWiki\r\n5;x=y\r\npedia\r\n0\r\nX-Trace: done\r\n\r\n", 9).unwrap();
        assert_eq!(body, b"Wikipedia");
        assert_eq!(summary.body_bytes, 9);
    }

    #[test]
    fn rejects_content_length_with_transfer_encoding() {
        assert_eq!(parse(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n", 9).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn rejects_duplicate_content_length() {
        assert_eq!(
            parse(
                b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\nx",
                9
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_oversized_content_length() {
        assert_eq!(
            parse(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\n", 5)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_oversized_chunked_body() {
        assert_eq!(
            parse(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\nabcdef\r\n0\r\n\r\n",
                5
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_chunk_size_overflow() {
        assert_eq!(
            parse(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nFFFFFFFFFFFFFFFFF\r\n",
                u64::MAX
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_unsupported_transfer_coding() {
        assert_eq!(
            parse(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\n", 9)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_header_limit() {
        let mut reader = Cursor::new(b"HTTP/1.1 200 OK\r\nX-Large: 123456789\r\n\r\n");
        let mut body = Vec::new();
        assert_eq!(
            read_response(&mut reader, &mut body, 24, 9)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn rejects_lf_only_lines() {
        assert_eq!(
            parse(b"HTTP/1.1 200 OK\n\n", 9).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn handles_no_body_status() {
        let (head, body, summary) =
            parse(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n", 0).unwrap();
        assert_eq!(head.status, 204);
        assert!(body.is_empty());
        assert_eq!(summary.body_bytes, 0);
    }

    #[test]
    fn bounds_close_delimited_body() {
        let (_, body, summary) = parse(b"HTTP/1.0 200 OK\r\n\r\nbody", 4).unwrap();
        assert_eq!(body, b"body");
        assert_eq!(summary.body_bytes, 4);
    }
}
