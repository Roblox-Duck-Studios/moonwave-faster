//! `moonwave`: the whole Moonwave CLI as one binary, for Rokit.
//!
//! - `moonwave extract ...` runs the extractor, which is built in.
//! - Anything else (`build`, `dev`, `--help`, ...) unpacks the embedded CLI
//!   (an Rspack bundle, the site template and the Docusaurus plugin) into the
//!   cache folder once per version, then runs it with Node.js. Docusaurus
//!   needs Node, so `node` has to be on PATH (or set `MOONWAVE_NODE`).

use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    process::{self, Command},
};

use anyhow::Context;
use clap::Parser;
use libmoonwave::{generate_docs_from_path, Args, Subcommand};

const PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.tar.gz"));
const PAYLOAD_ID: &str = env!("MOONWAVE_PAYLOAD_ID");
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<OsString> = env::args_os().collect();

    let result = if args.get(1).is_some_and(|arg| arg == "extract") {
        extract(args)
    } else {
        run_cli(&args[1..])
    };

    if let Err(error) = result {
        eprintln!("error: {error:#}");
        process::exit(1);
    }
}

/// Same as the `moonwave-extractor` binary.
fn extract(args: Vec<OsString>) -> anyhow::Result<()> {
    let Subcommand::Extract(subcommand) = Args::parse_from(args).subcommand;

    let path = match subcommand.input_path {
        Some(path) => path,
        None => env::current_dir()?,
    };
    let base_path = subcommand.base_path.unwrap_or_else(|| path.clone());

    generate_docs_from_path(&path, &base_path)
}

fn run_cli(args: &[OsString]) -> anyhow::Result<()> {
    let runtime_dir = unpack_payload().context("Could not unpack the Moonwave CLI")?;
    let cli = runtime_dir.join("dist").join("cli.cjs");

    let node = env::var_os("MOONWAVE_NODE").unwrap_or_else(|| "node".into());
    let mut command = Command::new(&node);
    command.arg(&cli).args(args);

    // The website build calls back into this binary to extract docs
    if env::var_os("MOONWAVE_EXTRACTOR_PATH").is_none() {
        command.env("MOONWAVE_EXTRACTOR_PATH", env::current_exe()?);
    }

    let node_error = |error: io::Error| {
        if error.kind() == ErrorKind::NotFound {
            anyhow::anyhow!(
                "Could not run `{}`. Moonwave builds its website with Docusaurus, which needs \
                 Node.js 20.19 or newer: install it from https://nodejs.org, or set \
                 MOONWAVE_NODE to the path of a node binary.",
                node.to_string_lossy()
            )
        } else {
            anyhow::Error::new(error).context(format!("Could not run {}", node.to_string_lossy()))
        }
    };

    // Replace this process with Node, so signals (Ctrl+C in `moonwave dev`)
    // and the exit code go straight through.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(node_error(command.exec()))
    }

    #[cfg(not(unix))]
    {
        let status = command.status().map_err(node_error)?;
        process::exit(status.code().unwrap_or(1));
    }
}

/// Unpacks the embedded payload into the cache folder, once per payload.
fn unpack_payload() -> anyhow::Result<PathBuf> {
    let root = cache_dir().join("moonwave-faster");
    let runtime_dir = root.join(format!("{VERSION}-{PAYLOAD_ID}"));

    if runtime_dir.join("dist").join("cli.cjs").is_file() {
        return Ok(runtime_dir);
    }

    fs::create_dir_all(&root).with_context(|| format!("Could not create {}", root.display()))?;

    // Unpack beside the final folder and rename it into place, so two
    // moonwave processes starting at once never see half a payload.
    let staging = root.join(format!(".{VERSION}-{PAYLOAD_ID}-{}", process::id()));
    let _ = fs::remove_dir_all(&staging);

    let archive = flate2::read::GzDecoder::new(PAYLOAD);
    tar::Archive::new(archive)
        .unpack(&staging)
        .with_context(|| format!("Could not unpack into {}", staging.display()))?;

    if let Err(error) = fs::rename(&staging, &runtime_dir) {
        let _ = fs::remove_dir_all(&staging);
        // Another process won the race: use its copy
        if !runtime_dir.join("dist").join("cli.cjs").is_file() {
            return Err(error).with_context(|| {
                format!("Could not move the payload to {}", runtime_dir.display())
            });
        }
    }

    remove_old_payloads(&root, &runtime_dir);

    Ok(runtime_dir)
}

/// Deletes payloads that other versions of this binary unpacked.
fn remove_old_payloads(root: &Path, keep: &Path) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let is_payload = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_digit()));

        if path != keep && is_payload && path.is_dir() {
            let _ = fs::remove_dir_all(&path);
        }
    }
}

/// The same folder the `cachedir` npm package (used by the CLI) picks.
fn cache_dir() -> PathBuf {
    let home = || env::var_os("HOME").map(PathBuf::from);

    let dir = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|home| home.join("Library").join("Caches"))
    } else {
        env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| home().map(|home| home.join(".cache")))
    };

    dir.unwrap_or_else(env::temp_dir)
}
