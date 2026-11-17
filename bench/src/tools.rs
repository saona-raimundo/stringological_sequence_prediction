//! The reference compressors: the programs installed on the system.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

/// A compressor run as a filter: name, program, arguments.
pub struct Compressor {
    /// The name shown in the tables.
    pub name: &'static str,
    program: &'static str,
    args: &'static [&'static str],
}

/// gzip (LZ77 with a 32 KiB window and Huffman codes), bzip2 (the
/// Burrows-Wheeler transform on blocks of 900 kB) and xz (LZMA2: LZ77 with a
/// 64 MiB window and a context-mixing range coder), each at its strongest
/// setting.
pub const COMPRESSORS: [Compressor; 3] = [
    Compressor { name: "gzip -9", program: "gzip", args: &["-9", "-n", "-c"] },
    Compressor { name: "bzip2 -9", program: "bzip2", args: &["-9", "-c"] },
    Compressor { name: "xz -9e", program: "xz", args: &["-9e", "-c"] },
];

impl Compressor {
    /// The size in bytes of the compressed data, container included.
    pub fn compressed_size(&self, data: &[u8]) -> std::io::Result<u64> {
        let mut child =
            Command::new(self.program).args(self.args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let mut input = child.stdin.take().expect("the input pipe");
        let mut output = child.stdout.take().expect("the output pipe");
        // Feed and drain at the same time: either pipe may fill up.
        let size = std::thread::scope(|scope| {
            let writer = scope.spawn(move || input.write_all(data));
            let mut compressed = Vec::new();
            let read = output.read_to_end(&mut compressed);
            writer.join().expect("the writer thread")?;
            read.map(|_| compressed.len() as u64)
        })?;
        let status = child.wait()?;
        if !status.success() {
            return Err(std::io::Error::other(format!("{} failed: {status}", self.program)));
        }
        Ok(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_compressors_run() {
        let data = vec![b'a'; 100_000];
        for compressor in &COMPRESSORS {
            let size = compressor.compressed_size(&data).unwrap();
            assert!(size > 10 && size < 400, "{}: {size} bytes", compressor.name);
        }
    }
}
