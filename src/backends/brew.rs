use super::{PackageBackend, SearchCandidate};
use anyhow::{bail, Context, Result};
use clap::parser;
use std::future::Future;
use std::pin::Pin;
use std::process::Stdio;
use tokio::process::Command;

pub struct BrewBackend;

impl PackageBackend for BrewBackend {
    fn name(&self) -> &'static str {
        "brew"
    }

    fn is_available(&self) -> bool {
        std::process::Command::new("brew")
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn search<'a>(&'a self, keyword: &'a str) -> Pin<Box<dyn Future<Output = Result<Vec<SearchCandidate>>> + Send + 'a>> {
        Box::pin(async move {
            let output = Command::new("brew")
                .args(["search", keyword])
                .output()
                .await
                .context("brew search の実行に失敗しました")?;
            

            let stdout = String::from_utf8_lossy(&output.stdout);
            Ok(parse_brew_search(&stdout))
        })
    }

    fn is_installed<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'a>> {
        Box::pin(async move {
            let mut cmd = Command::new("brew");

            cmd.arg("list");
            if cask {
                cmd.arg("--cask");
            }
            cmd.arg(id);

            let status = cmd
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .await
                .context("brew list の実行に失敗しました")?;

            Ok(status.success())
        })
    }

    fn install<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let mut cmd = Command::new("brew");

            cmd.arg("install");
            if cask {
                cmd.arg("--cask");
            }
            cmd.arg(id);

            let status = cmd
                .status()
                .await
                .context("brew install の起動に失敗しました")?;

            if !status.success() {
                bail!("brew install {} が失敗しました (exit: {})", id, status);
            }

            Ok(())
        })
    }

    fn uninstall<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(async move {
            let mut cmd = Command::new("brew");

            cmd.arg("uninstall");
            if cask {
                cmd.arg("--cask");
            }
            cmd.arg(id);

            let status = cmd
                .status()
                .await
                .context("brew uninstall の起動に失敗しました")?;

            if !status.success() {
                bail!("brew uninstall {} が失敗しました (exit: {}", id, status);
            }

            Ok(())
        })
    }
}

// `brew search` の標準出力から Formulae と Casks をパースする
fn parse_brew_search(stdout: &str) -> Vec<SearchCandidate> {
    let mut candidates = Vec::new();
    let mut is_cask = false;

    for line in stdout.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("==> Formulae") {
            is_cask = false;
            continue;
        }

        if trimmed.starts_with("==> Casks") {
            is_cask = true;
            continue;
        }

        if trimmed.starts_with("==>") {
            continue;
        }

        // brew search は複数列スペース区切りで出力されることがあるため分割
        for token in trimmed.split_whitespace() {
            let label = if is_cask {
                format!("{} [Homebrew (Cask / GUI)]", token)
            }
            else
            {
                format!("{} [Homebrew (Formula / CUI)]", token)
            };

            candidates.push(SearchCandidate {
                backend: "brew".to_string(),
                id: token.to_string(),
                display_label: label,
                cask: is_cask,
            });
        }
    }

    candidates
}
