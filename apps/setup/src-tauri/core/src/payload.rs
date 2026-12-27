//! The program files inside the setup exe: a small JSON header followed by all
//! files as one Brotli stream. Every file is checked against its SHA-256.
use crate::{error::{Code, Explain}, manifest, Fail, Outcome};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::{self, Read, Write}, path::Path};

const MAGIC: &[u8; 8] = b"WTSETUP1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Header {
    pub version: String,
    /// `x64` or `arm64`.
    pub arch: String,
    pub files: Vec<Entry>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry { pub path: String, pub size: u64, pub sha256: String }

impl Header {
    pub fn total_size(&self) -> u64 { self.files.iter().map(|f| f.size).sum() }
}

pub fn pack(folder: &Path, version: &str, arch: &str) -> io::Result<Vec<u8>> {
    let mut paths = Vec::new();
    collect(folder, "", &mut paths)?;
    paths.sort();
    let mut files = Vec::new();
    for path in paths {
        let data = fs::read(folder.join(&path))?;
        files.push(Entry { size: data.len() as u64, sha256: hex(&Sha256::digest(&data)), path });
    }
    let header = Header { version: version.into(), arch: arch.into(), files };
    let json = serde_json::to_vec(&header)?;
    let mut out = MAGIC.to_vec();
    out.extend((json.len() as u32).to_le_bytes());
    out.extend(json);
    let mut brotli = brotli::CompressorWriter::new(out, 1 << 16, 10, 24);
    for file in &header.files { io::copy(&mut fs::File::open(folder.join(&file.path))?, &mut brotli)?; }
    brotli.flush()?;
    Ok(brotli.into_inner())
}

fn collect(root: &Path, prefix: &str, out: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(root.join(prefix))? {
        let entry = entry?;
        let name = entry.file_name().into_string().map_err(|_| io::Error::other("a file name is not valid Unicode"))?;
        let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if entry.file_type()?.is_dir() { collect(root, &path, out)? } else { out.push(path) }
    }
    Ok(())
}

pub struct Payload<'a> { pub header: Header, stream: &'a [u8] }

impl<'a> Payload<'a> {
    pub fn parse(bytes: &'a [u8]) -> Outcome<Self> {
        const DAMAGED: &str = "This setup file is damaged. Please download it again.";
        let damaged = || Fail::new(Code::Failed, DAMAGED);
        let rest = bytes.strip_prefix(MAGIC).ok_or_else(damaged)?;
        let (len, rest) = rest.split_first_chunk::<4>().ok_or_else(damaged)?;
        let (json, stream) = rest.split_at_checked(u32::from_le_bytes(*len) as usize).ok_or_else(damaged)?;
        let header: Header = serde_json::from_slice(json).explain(DAMAGED)?;
        if header.files.iter().any(|f| !manifest::is_safe(&f.path)) { return Err(damaged()); }
        Ok(Self { header, stream })
    }

    /// Writes every file below `dest`. `progress` gets 0.0..=1.0.
    pub fn extract(&self, dest: &Path, progress: &dyn Fn(f32)) -> Outcome<()> {
        const DAMAGED: &str = "This setup file is damaged. Please download it again.";
        const WRITE: &str = "Setup couldn't write its files. The disk may be full.";
        let total = self.header.total_size().max(1) as f32;
        let mut stream = brotli::Decompressor::new(self.stream, 1 << 16);
        let mut buffer = vec![0u8; 1 << 16];
        let mut done = 0u64;
        for file in &self.header.files {
            let path = dest.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).explain(WRITE)?;
            let mut out = fs::File::create(&path).explain(WRITE)?;
            let (mut hash, mut left) = (Sha256::new(), file.size);
            while left > 0 {
                let want = buffer.len().min(left as usize);
                let got = stream.read(&mut buffer[..want]).explain(DAMAGED)?;
                if got == 0 { return Err(Fail::because(DAMAGED, format!("{} ends early", file.path))); }
                hash.update(&buffer[..got]);
                out.write_all(&buffer[..got]).explain(WRITE)?;
                left -= got as u64;
                done += got as u64;
                progress(done as f32 / total);
            }
            if hex(&hash.finalize()) != file.sha256 { return Err(Fail::because(DAMAGED, format!("{} has a wrong checksum", file.path))); }
        }
        Ok(())
    }
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction::tests::temp;

    #[test]
    fn round_trip_and_damage() {
        let (from, to) = (temp("pack-from"), temp("pack-to"));
        fs::create_dir_all(from.join("sub")).unwrap();
        fs::write(from.join("a.exe"), vec![7u8; 200_000]).unwrap();
        fs::write(from.join("sub/b.txt"), "hello").unwrap();
        fs::write(from.join("empty"), "").unwrap();
        let mut bytes = pack(&from, "1.2.3", "x64").unwrap();
        let payload = Payload::parse(&bytes).unwrap();
        assert_eq!((payload.header.version.as_str(), payload.header.files.len()), ("1.2.3", 3));
        payload.extract(&to, &|_| ()).unwrap();
        assert_eq!(fs::read(to.join("a.exe")).unwrap(), vec![7u8; 200_000]);
        assert_eq!(fs::read_to_string(to.join("sub/b.txt")).unwrap(), "hello");
        assert!(to.join("empty").is_file());
        let last = bytes.len() - 4;
        bytes[last] ^= 0xff;
        assert!(Payload::parse(&bytes).unwrap().extract(&to, &|_| ()).is_err());
        assert!(Payload::parse(b"nonsense").is_err());
        for dir in [from, to] { fs::remove_dir_all(dir).unwrap(); }
    }
}
