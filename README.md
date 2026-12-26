# Packer
Packerは、Windows、macOS、Linuxに対応したクラスプラットフォームのパッケージマネージャです。

wingetとHomebrew、flatpakを利用し、OSによるパッケージマネージャや設定ファイルの差異を吸収することが目的です。

![packer](./docs/packer.png)

## OS毎のバックエンド
### Windows
- WinGet

### macOS
#### CUI
- Homebrew

#### GUI・fonts
- Homebrew Cask

### Linux
#### CUI
- Homebrew

#### GUI
- Flatpak

## コマンド
```sh
pack install <パケージ・アプリ名>
```
