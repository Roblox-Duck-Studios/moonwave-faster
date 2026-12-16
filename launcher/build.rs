//! Packs the CLI payload (built by `npm run payload` in `cli/`) into a
//! .tar.gz that `main.rs` embeds with `include_bytes!`.

use std::{
    env,
    hash::Hasher,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

use flate2::{write::GzEncoder, Compression};
use walkdir::WalkDir;

/// FNV-1a, so the payload id does not depend on the Rust version.
struct Fnv1a(u64);

impl Hasher for Fnv1a {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=MOONWAVE_PAYLOAD_DIR");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let payload_dir = env::var_os("MOONWAVE_PAYLOAD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("../cli/payload"));

    println!("cargo:rerun-if-changed={}", payload_dir.display());

    if !payload_dir.join("dist/cli.cjs").is_file() {
        panic!(
            "\n\nThe CLI payload was not found at {}.\n\
             Build it first: in cli/, run `npm ci` and then `npm run payload`.\n\n",
            payload_dir.display()
        );
    }

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("payload.tar.gz");
    let tarball = pack(&payload_dir);

    let mut hasher = Fnv1a(0xcbf2_9ce4_8422_2325);
    hasher.write(&tarball);
    println!(
        "cargo:rustc-env=MOONWAVE_PAYLOAD_ID={:016x}",
        hasher.finish()
    );

    std::fs::write(&out_path, tarball).unwrap();
}

/// Packs `dir` with sorted entries and fixed metadata, so the same files
/// always give the same bytes (and the same payload id).
fn pack(dir: &Path) -> Vec<u8> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::best());
    {
        let mut builder = tar::Builder::new(BufWriter::new(&mut gz));

        for entry in WalkDir::new(dir).sort_by_file_name() {
            let entry = entry.unwrap();
            if !entry.file_type().is_file() {
                continue;
            }

            println!("cargo:rerun-if-changed={}", entry.path().display());

            let relative = entry.path().strip_prefix(dir).unwrap();
            // Forward slashes in the archive, whatever the host OS
            let name = relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");

            let contents = std::fs::read(entry.path()).unwrap();
            let mut header = tar::Header::new_gnu();
            header.set_size(contents.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(0);
            header.set_cksum();
            builder
                .append_data(&mut header, name, &contents[..])
                .unwrap();
        }

        builder.into_inner().unwrap().flush().unwrap();
    }
    gz.finish().unwrap()
}
