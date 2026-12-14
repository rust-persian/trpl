use anyhow::{Context, Result};

/// Clones or fetches the repository, checks out the latest commit
/// of `branch`, and returns its SHA.
pub fn sync(repo_url: &str, branch: &str, dest: &std::path::Path) -> Result<String> {
    let dir = dest
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("non-UTF-8 path: {dest:?}"))?;

    if dest.join(".git").exists() {
        git(&["-C", dir, "remote", "set-url", "origin", repo_url])?;
        git(&["-C", dir, "fetch", "--prune", "origin"])?;
    } else {
        git(&["clone", repo_url, dir])?;
    }

    let target = format!("origin/{branch}");
    git(&["-C", dir, "checkout", "--force", "--detach", &target])?;

    git(&["-C", dir, "rev-parse", "HEAD"])
}

/// Runs a git command and returns its trimmed stdout.
fn git(args: &[&str]) -> Result<String> {
    let out = std::process::Command::new("git")
        .args(args)
        .output()
        .with_context(|| format!("failed to execute `git {args:?}`"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);

        anyhow::bail!("`git {args:?}` failed ({}): {}", out.status, stderr.trim());
    }

    let stdout = String::from_utf8(out.stdout)
        .map_err(|e| anyhow::anyhow!("git stdout is not valid UTF-8: {e}"))?;

    Ok(stdout.trim().to_string())
}
