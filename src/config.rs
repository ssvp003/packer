use crate::models::{OsPackageSpec, TargetOs};
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use toml_edit::{value, DocumentMut, InlineTable, Item, Table};

pub struct ConfigManager {
    path: PathBuf,
    doc: DocumentMut,
}

impl ConfigManager {
    // 全OS共通のデフォルトパス: ~/.config/packer/package.toml
    pub fn default_path() -> Result<PathBuf> {
        let home = dirs::home_dir().context("ホームディレクトリを取得できませんでした")?;

        Ok(home.join(".config").join("packer").join("package.toml"))
    }

    // 指定パスから package.toml を読み込む（存在しない場合は空のドキュメントを作成）
    pub fn load_from(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let doc = if path.exists() {
            let context = fs::read_to_string(&path)
                .with_context(|| format!("設定ファイルの読み込みに失敗: {:?}", path))?;

            context
                .parse::<DocumentMut>()
                .context("package.toml のパースに失敗しました")?
        }
        else
        {
            let mut new_doc = DocumentMut::new();
            let mut package_table = Table::new();

            package_table.set_implicit(true);
            new_doc["packages"] = Item::Table(package_table);
            new_doc
        };

        Ok(Self { path, doc })
    }

    // ファイルへ保存（親ディレクトリがなければ自動作成）
    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("ディレクトリの作成に失敗: {:?}", parent))?;
        }

        fs::write(&self.path, &self.doc.to_string())
            .with_context(|| format!("設定ファイルの書き込みに失敗: {:?}", self.path))?;

        Ok(())
    }

    // [packages] テーブル内の全アプリ名を取得（syncの順次走査用）
    pub fn list_package_names(&self) -> Vec<String> {
        self.doc
            .get("packages")
            .and_then(|item| item.as_table())
            .map(|table| table.iter().map(|(k, _)| k.to_string()).collect())
            .unwrap_or_default()
    }

    // アプリセクション自体が存在するか確認（uninstall時の管理外判定用）
    pub fn has_package(&self, app_name: &str) -> bool {
        self.doc
            .get("packages")
            .and_then(|p| p.as_table())
            .and_then(|t| t.get(app_name))
            .is_some()
    }

    // 指定アプリ・指定OSの設定を取得
    pub fn get_os_spec(&self, app_name: &str, os: TargetOs) -> Option<OsPackageSpec> {
        let os_item = self.doc
            .get("packages")?
            .as_table()?
            .get(app_name)?
            .as_table()?
            .get(os.as_str())?;

        // インラインテーブル { ... } と通常テーブルの両方に対応
        let ignore = os_item
            .get("ignore")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if ignore {
            return Some(OsPackageSpec::Ignored);
        }

        let backend = os_item.get("backend")?.as_str()?.to_string();
        let id = os_item.get("id")?.as_str()?.to_string();
        let cask = os_item
            .get("cask")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        Some(OsPackageSpec::Installed { backend, id, cask })
    }

    // 指定アプリ・指定OSの設定をインラインテーブル形式で追記・更新
    pub fn set_os_spec(&mut self, app_name: &str, os: TargetOs, spec: &OsPackageSpec) {
        // [packages] がなければ作成（ヘッダのみの空テーブルは非表示にする）
        if !self.doc.contains_key("packages") {
            let mut pkg_table = Table::new();
            
            pkg_table.set_implicit(true);
            self.doc["packages"] = Item::Table(pkg_table);
        }

        let packages = self.doc["packages"].as_table_mut().unwrap();
        if !packages.contains_key(app_name) {
            packages[app_name] = Item::Table(Table::new());
        }

        let app_table = packages[app_name].as_table_mut().unwrap();
        let mut inline = InlineTable::new();

        match spec {
            OsPackageSpec::Installed { backend, id, cask } => {
                inline.insert("backend", backend.as_str().into());
                inline.insert("id", id.as_str().into());
                if *cask {
                    inline.insert("cask", true.into());
                }
            }

            OsPackageSpec::Ignored => {
                inline.insert("ignore", true.into());
            }
        }

        app_table[os.as_str()] = value(inline);
    }

    // 通常アンインストール時: [packages.<app_name>] セクションごと削除
    pub fn remove_package(&mut self, app_name: &str) -> bool {
        if let Some(packages) = self.doc.get_mut("packages").and_then(|p| p.as_table_mut()) {
            return packages.remove(app_name).is_some();
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_and_modify_toml_preserving_comments() {
        let initial_toml = r#"
# ユーザー独自のコメント
[packages.vscode]
windows = { backend = "winget", id = "Microsoft.VisualStudioCode" }
"#;
        let doc = initial_toml.parse::<DocumentMut>().unwrap();
        let mut mgr = ConfigManager {
            path: PathBuf::from("/tmp/dummy.toml"),
            doc,
        };

        // 1. 既存データの読み取り
        assert_eq!(
            mgr.get_os_spec("vscode", TargetOs::Windows),
            Some(OsPackageSpec::Installed {
                backend: "winget".into(),
                id: "Microsoft.VisualStudioCode".into(),
                cask: false,
            })
        );
        assert_eq!(mgr.get_os_spec("vscode", TargetOs::Linux), None);

        // 2. Linux設定の自動追記（sync時の挙動）
        mgr.set_os_spec(
            "vscode",
            TargetOs::Linux,
            &OsPackageSpec::Installed {
                backend: "flatpak".into(),
                id: "com.visualstudio.code".into(),
                cask: false,
            },
        );

        // 3. macOS専用アプリのLinux側 ignore 記録
        mgr.set_os_spec("raycast", TargetOs::Linux, &OsPackageSpec::Ignored);

        let output = mgr.doc.to_string();
        // コメントが維持されているか確認
        assert!(output.contains("# ユーザー独自のコメント"));
        assert!(output.contains(r#"linux = { backend = "flatpak", id = "com.visualstudio.code" }"#));
        assert!(output.contains(r#"linux = { ignore = true }"#));

        // 4. セクションごとの削除（通常 uninstall の挙動）
        assert!(mgr.remove_package("raycast"));
        assert!(!mgr.has_package("raycast"));
    }
}
