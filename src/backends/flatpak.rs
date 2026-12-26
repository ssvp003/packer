use super::{PackageBackend, SearchCandidate};
use anyhow::{bail, Context, Result};
use std::future::Future;
use std::pin::Pin;
use std::process::Stdio;
use tokio::process::Command;

pub struct FlatpakBackend;

impl PackageBackend for FlatpakBackend {
    fn name(&self) -> &'static str {
        "flatpak"
    }

    fn is_available(&self) -> bool {
        std::process::Command::new("flatpak")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn search<'a>(&'a self, keyword: &'a str) -> Pin<Box<dyn Future<Output = Result<Vec<SearchCandidate>>> + Send + 'a>> {
        Box::pin(async move {
            let output = Command::new("flatpak")
                .args(["search", "--columns=application,name", keyword])
                .output()
                .await
                .context("flatpak search の実行に失敗しました")?;

            let stdout = String::from_utf8_lossy(&output.stdout);
            Ok(parse_flatpak_search(&stdout))
        })
    }

    fn is_installed<'a>(&'a self, id: &'a str, _cask: bool) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'a>> {
        Box::pin(async move {
            let status = Command::new("flatpak")
                .args(["info", id])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .await
                .context("flatpak info の実行に失敗しました")?;

            Ok(status.success())
        })
    }

    fn install<'a>(&'a self, id: &'a str, _cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let status = Command::new("flatpak")
                .args(["install", "-y", id])
                .status()
                .await
                .context("flatpak install の起動に失敗しました")?;

            if !status.success() {
                bail!("flatpak install {} が失敗しました (exit: {})", id, status);
            }

            Ok(())
        })
    }

    fn uninstall<'a>(&'a self, id: &'a str, _cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let status = Command::new("flatpak")
                .args(["uninstall", "-y", id])
                .status()
                .await
                .context("flatpak uninstall の起動に失敗しました")?;

            if !status.success() {
                bail!("flatpak uninstall {} が失敗しました (exit: {})", id, status);
            }

            Ok(())
        })
    }
}

// `flatpak search --columns=application,name` (タブ区切り) をパースする
fn parse_flatpak_search(stdout: &str) -> Vec<SearchCandidate> {
    let mut candidates = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "No matches found" {
            continue;
        }

        let mut parts = trimmed.split('\t');
        if let Some(app_id) = parts.next() {
            let app_id = app_id.trim();

            // ヘッダ行が混入した場合の除外
            if app_id.is_empty() || app_id == "Application ID" {
                continue;
            }

            let app_name = parts.next().map(|s| s.trim()).unwrap_or(app_id);

            candidates.push(SearchCandidate {
                backend: "flatpak".to_string(),
                id: app_id.to_string(),
                display_label: format!("{} ({}) [Flatpak (GUI)]", app_name, app_id),
                cask: false,
            });
        }
    }

    candidates
}
