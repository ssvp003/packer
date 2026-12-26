# Packer 設計仕様書

## 1. 技術スタック・基本構成

* **開発言語:** Rust
* **設定ファイル形式:** TOML
* **設定ファイル配置パス（全OS共通）:** `~/.config/packer/package.toml`
  * インストール履歴の自動記録（ロックファイル）および dotfiles による環境同期に使用。

```sh
packer/
├── Cargo.toml
└── src/
    ├── main.rs            # エントリーポイント・CLIルーティング
    ├── cli.rs             # clapによるサブコマンド・オプション定義
    ├── config.rs          # package.toml の読み込み・toml_editによる更新処理
    ├── models.rs          # PackageEntry, Backend種別などのデータ構造
    ├── commands/
    │   ├── mod.rs
    │   ├── install.rs     # pack install のロジック
    │   ├── sync.rs        # pack sync (--prune, -y) のロジック
    │   └── uninstall.rs   # pack uninstall (--local) のロジック
    └── backends/
        ├── mod.rs         # Backendトレイト定義 (search, install, uninstall, is_installed)
        ├── winget.rs      # Windows (WinGet) 実装
        ├── brew.rs        # macOS / Linux (Homebrew) 実装
        └── flatpak.rs     # Linux (Flatpak) 実装

```

一度にすべてを作らず、以下の順で段階的に動く状態を作るのが安全です。
1. Step 1: CLIとTOMLパーサーの土台作り
	• clap でサブコマンドの骨組みを作り、toml_edit でサンプルの package.toml を読み書きできる単体テストを通します。
2. Step 2: バックエンド抽象化と1OS分の実装
	• Backend トレイトを定義し、まずは今お使いのメインOSのバックエンド（例：brew.rs または winget.rs）だけを実装します。
3. Step 3: install → uninstall → sync の順でコマンド実装
	• 最もシンプルな install を通し、次に uninstall、最後にエッジケースの多い sync を実装します。
4. Step 4: 他OS対応と初期セットアップスクリプトの同梱
	• Linuxの並行検索や、初回起動時のパッケージマネージャー自動セットアップ処理を組み込みます。

---

## 2. OSごとの配布・依存関係セットアップ

導入時に各OSの標準・推奨パッケージマネージャーを自動検出し、不足分があれば同梱スクリプトでセットアップします。

| 対象OS | 利用バックエンド | 導入時の挙動・依存関係 |
| :--- | :--- | :--- |
| **Windows** | `WinGet` | OS内蔵のため、**Packer本体のみ**を導入。 |
| **macOS** | `Homebrew` | **Homebrewインストールスクリプト**を同梱。導入済みの場合はPacker本体のみ導入。 |
| **Linux** | `Homebrew` / `Flatpak` | **両方のインストールスクリプト**を同梱。片方のみ導入済みの場合は不足分＋本体を導入。 |

---

## 3. コマンド別仕様

### 3.1 `pack install <キーワード・アプリ名>`（インストール）

指定されたキーワードから裏でパッケージ検索を行い、正式IDを特定してインストールします。複数候補がある場合は対話プロンプトでユーザーに選択させます。

* **Windows (`WinGet`)**
  * `winget search "<キーワード>"` で検索し、取得したIDをインストール。
* **macOS (`Homebrew`)**
  * `brew search <キーワード>` の標準出力から `==> Formulae`（CUI）と `==> Casks`（GUI）のどちらにヒットしたかを判定。
  * `Casks` の場合は `--cask` フラグを付与して `brew install` を実行。
* **Linux (`Homebrew` + `Flatpak`)**
  * `brew search <キーワード>` と `flatpak search --columns=application,name <キーワード>` を**並行実行**。
  * 両方で見つかった場合（例: `neovim`, `firefox`）は、`1. Homebrew (CUI)` / `2. Flatpak (GUI)` の選択プロンプトを表示。

---

### 3.2 `pack sync`（環境同期・dotfiles復元）

別のPCや異なるOSへ `package.toml` を持ち込んだ際、コマンド一発で環境を再現・ファイル更新します。

#### 基本フロー
`package.toml` の `[packages]` を上から順に走査し、実行環境のOSキーの有無で分岐します。

1. **自分のOSキーが記載済みの場合**
   * 検索をスキップし、記録済みの `backend` と `id` を使って即座にインストール（高速・確実）。
2. **自分のOSキーが未記載の場合**（例：macOSで作ったファイルをWindowsで初めて同期）
   * 親キー名（例: `vscode`）を使って自OSの検索コマンドを自動実行。
   * 見つかったIDをインストールし、`package.toml` に自OSのセクションを**自動追記**（使うほど設定ファイルが育つ設計）。

#### `pack sync` のエッジケース処理

| ケース | 挙動・対策 |
| :--- | :--- |
| **① 手動でインストール済み** | 事前に `winget list --id <ID>` / `brew list` / `flatpak list` で存在確認。<br>導入済みならスキップして `[SKIP] <app> is already installed` と表示し、TOMLに未記載なら正式IDを自動追記。 |
| **② 対象OSにアプリがない**<br>（例: Windowsで `raycast` を同期） | 検索結果が0件の場合はエラー終了せず警告を出してスキップ。<br>プロンプトで「次回以降もスキップするか？」を確認し、許可されたら `windows = { ignore = true }` を記録。 |
| **③ 検索で複数候補が出た** | 通常時は対話プロンプトで選択させて結果を保存。<br>CIや無人実行向けに `--non-interactive`（`-y`）オプションを用意し、指定時はスキップして最後に一覧表示。 |
| **④ TOMLから消されたアプリ**<br>（逆同期・削除の扱い） | 誤削除を防ぐため、**デフォルトは非破壊的（追記・インストールのみ）**とする。<br>TOMLにないローカルアプリを消したい場合は明示的な `pack sync --prune` オプションで対応。 |

---

### 3.3 `pack uninstall <アプリ名>`（アンインストール）

#### 削除スコープの仕様（エッジケース①）
デフォルトでは**全環境からの廃止**とし、単一OSのみ除外したい場合はオプションで切り分けます。

* **通常実行（`pack uninstall <アプリ名>`）**
  * システムからアンインストール ＋ `package.toml` の `[packages.<アプリ名>]` **セクションごと削除**。
* **ローカル限定削除（`pack uninstall --local <アプリ名>`）**
  * システムからアンインストール ＋ 該当OSのキーを `{ ignore = true }` に書き換え（他OSの環境を壊さず、かつ次回 `sync` 時の再インストールを防止）。

#### その他のエッジケース処理

| ケース | 挙動・対策 |
| :--- | :--- |
| **② 他アプリから依存されている** | パッケージマネージャーの標準出力・標準エラーをそのまま表示。<br>終了コードが `0` 以外（失敗）の場合は、実態との不整合を防ぐため **`package.toml` を書き換えずに終了**。 |
| **③ TOML未記載（管理外）のアプリ** | 「`package.toml` には記録されていませんが、システム上のパッケージマネージャーで検索してアンインストールしますか？」と確認プロンプトを表示。 |

---

## 4. `package.toml` データ構造サンプル

OSをまたいで利用した際や、OS固有アプリを除外した際の実際の記述イメージです。

```toml
# 複数OSで別々のバックエンド・IDがマージされた例
[packages.vscode]
windows = { backend = "winget", id = "Microsoft.VisualStudioCode" }
linux = { backend = "flatpak", id = "com.visualstudio.code" }

# 全OS共通のツール（CUI）
[packages.ripgrep]
windows = { backend = "winget", id = "BurntSushi.ripgrep.MSVC" }
macos = { backend = "brew", id = "ripgrep" }
linux = { backend = "brew", id = "ripgrep" }

# macOS専用アプリ（Caskフラグ付き）と、Windowsでの無視設定
[packages.raycast]
macos = { backend = "brew", id = "raycast", cask = true }
windows = { ignore = true }
```
