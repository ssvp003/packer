pub mod brew;
pub mod flatpak;
pub mod winget;

use anyhow::{Ok, Result, bail};
use std::future::Future;
use std::pin::Pin;

// 検索で見つかった1候補を表す共通構造体
#[derive(Debug, Clone)]
pub struct SearchCandidate {
    // バックエンド名 ("brew" | "flatpak" | "winget")
    pub backend: String,

    // パッケージの正式ID
    pub id: String,

    // 対話プロンプトに表示する説明・種別ラベル (例: "Homebrew (Formula)", "Flatpak (GUI)")
    pub display_label: String,

    // Homebrew Cask フラグ
    pub cask: bool,
}

// 各パッケージマネージャーの共通インターフェース
pub trait PackageBackend: Send + Sync {
    // バックエンド識別子 ("brew", "flatpak", "winget")
    fn name(&self) -> &'static str;

    // この環境にコマンド自体がインストールされているか
    fn is_available(&self) -> bool;

    // キーワードでパッケージを検索
    fn search<'a>(&'a self, keyword: &'a str) -> Pin<Box<dyn Future<Output = Result<Vec<SearchCandidate>>> + Send + 'a>>;

    // 指定IDのパッケージがすでにローカルにインストール済みか確認
    fn is_installed<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<bool>> + Send + 'a>>;

    // パッケージのインストール実行
    fn install<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

    // パッケージのアンインストール実行
    fn uninstall<'a>(&'a self, id: &'a str, cask: bool) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;
}

// バックエンド名文字列から対応する実装インスタンスを取得
pub fn get_backend(name: &str) -> Result<Box<dyn PackageBackend>> {
    match name {
        "brew" => Ok(Box::new(brew::BrewBackend)),
        "flatpak" => Ok(Box::new(flatpak::FlatpakBackend)),
        "winget" => Ok(Box::new(winget::WingetBackend)),
        other => bail!("未知のバックエンドです: {}", other),
    }
}
