//! Registry tarballs (`.crate`, npm `.tgz`), handled by the tar CLI.

use std::fs::{self, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// Extracts a gzipped tarball into `dest` and returns its single top-level directory.
///
/// tar keeps entries inside `dest`, except with `--strip-components`, which turns `a//b` into `/b`.
/// Repository metadata is skipped: a crafted `.git` would run its hooks and config in agents' git
/// commands.
pub fn extract(bytes: &[u8], dest: &Path) -> Result<PathBuf> {
    fs::create_dir_all(dest)?;

    let mut cmd = Command::new("tar");
    cmd.args(["-xzf", "-", "--no-same-owner", "--exclude=.git", "--exclude=.jj", "-C"]).arg(dest);
    tar(cmd, bytes)?;

    let entries = fs::read_dir(dest)?.collect::<Result<Vec<_>, _>>()?;
    let mut dirs = entries.iter().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(fs::DirEntry::path);
    let (Some(dir), None) = (dirs.next(), dirs.next()) else {
        bail!("expected a single top-level directory");
    };

    // The archive may give it a mode that prevents reading or moving it.
    fs::set_permissions(&dir, Permissions::from_mode(0o755))?;

    Ok(dir)
}

/// Content of the `member` file in a gzipped tarball.
pub fn read(bytes: &[u8], member: &str) -> Option<Vec<u8>> {
    let mut cmd = Command::new("tar");
    cmd.args(["-xzOf", "-", "--", member]);
    tar(cmd, bytes).ok()
}

fn tar(mut cmd: Command, input: &[u8]) -> Result<Vec<u8>> {
    let mut child =
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().context("run tar")?;

    let mut stdin = child.stdin.take().expect("piped stdin");

    let out = std::thread::scope(|s| {
        s.spawn(move || stdin.write_all(input));
        child.wait_with_output()
    })?;

    if !out.status.success() {
        bail!("tar: {}", String::from_utf8_lossy(&out.stderr).trim());
    }

    Ok(out.stdout)
}
