//! Decompression of gzip and zstd captures, such as `.pcap.gz` and `.pcap.zst`

use anyhow::{Context, Result};
use std::borrow::Cow;
use std::io::Read;

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

/// Decompresses data if it's gzip or zstd, and otherwise returns it as is.
///
/// This goes by the data rather than a file name, which isn't always known.
pub fn decompress(data: &[u8]) -> Result<Cow<'_, [u8]>> {
    let mut out = Vec::new();
    if data.starts_with(&GZIP_MAGIC) {
        flate2::read::MultiGzDecoder::new(data)
            .read_to_end(&mut out)
            .context("Failed to decompress gzip data")?;
    } else if data.starts_with(&ZSTD_MAGIC) {
        // The decoder stops after each frame, and a file can have several
        let mut rest = data;
        while !rest.is_empty() {
            ruzstd::decoding::StreamingDecoder::new(&mut rest)
                .context("Failed to read zstd header")?
                .read_to_end(&mut out)
                .context("Failed to decompress zstd data")?;
        }
    } else {
        return Ok(Cow::Borrowed(data));
    }
    Ok(Cow::Owned(out))
}
