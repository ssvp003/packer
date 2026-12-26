use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "pack", version, about = "Cross-platform package manager wrapper")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    // キーワードからパッケージを検索してインストールし、package.toml に記録
    Install {
        // 検索するキーワードまたはアプリ名
        keyword: String,
    },

    // package.toml を元に環境を同期・復元
    Sync {
        // 対話プロンプトをスキップし、複数候補がある場合はスキップして最後に一覧表示
        #[arg(short = 'y', long = "non-interactive")]
        non_interactive: bool,

        // package.toml に記載されていないローカルのパッケージを削除
        #[arg(long)]
        prune: bool,
    },

    // パッケージをアンインストールし、package.toml を更新
    Uninstall {
        // アンインストールするアプリ名
        app_name: String,

        // 他OSの設定は残し、現在のOSのみ除外（ignore = true）として扱います
        #[arg(long)]
        local: bool,
    },
}
