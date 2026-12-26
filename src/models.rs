use anyhow::{bail, Result};

// 実行環境のOS種別（TOMLのキー名に対応）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetOs {
    Windows,
    Macos,
    Linux,
}

impl TargetOs {
    // 現在の実行環境のOSを自動取得
    pub fn current() -> Result<Self> {
        match std::env::consts::OS {
            "windows" => Ok(Self::Windows),
            "macos" => Ok(Self::Macos),
            "linux" => Ok(Self::Linux),
            other => bail!("Unsupported OS: {}", other),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Macos => "macos",
            Self::Linux => "linux",
        }
    }
}

// package.toml の各OSキーに紐づく設定値
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsPackageSpec {
    // 通常インストール対象
    Installed {
        backend: String,
        id: String,
        cask: bool,
    },

    // このOSではスキップ対象: { ignore = true }
    Ignored,
}

