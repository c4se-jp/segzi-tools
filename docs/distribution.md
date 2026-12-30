# 配布と資源計測

## GitHub Releases

[GitHub Releases](https://github.com/c4se-jp/segzi-tools/releases/latest) で、辭書を埋込んだ `segzify` を配布する。アーカイブのファイル名には版と對應環境が入る。

| 環境 | ファイル名の末尾 |
| --- | --- |
| macOS（Apple Silicon） | `aarch64-apple-darwin.tar.gz` |
| macOS（Intel） | `x86_64-apple-darwin.tar.gz` |
| Linux（64 bit ARM、glibc 2.35 以降） | `aarch64-unknown-linux-gnu.tar.gz` |
| Linux（64 bit x86、glibc 2.35 以降） | `x86_64-unknown-linux-gnu.tar.gz` |
| Windows（64 bit x86） | `x86_64-pc-windows-msvc.zip` |

展開した實行ファイルを `PATH` の通ったディレクトリへ置き、`segzify --version` で確認する。ダウンロードしたアーカイブの SHA-256 は同じリリースの `SHA256SUMS` と照合できる。

### 公開手順

`main` の公開對象コミットに `Cargo.toml` の `package.version` と一致するタグを打って push する。版が `0.1.0` ならタグは `v0.1.0` とする。

```sh
git tag -a v0.1.0 -m 'segzify v0.1.0'
git push origin v0.1.0
```

全ての環境でビルドと變換の動作確認が通ると、GitHub Actions がライセンスを同梱したアーカイブと `SHA256SUMS` を公開する。
`licenses/Lindera.txt` は [Lindera 6.2.0 のソースにあるライセンス](https://github.com/lindera/lindera/blob/0482efcc46b5ec518b7238efae55e9fed9bba0c0/LICENSE) と一致させてゐる。Lindera の更新時は上流のライセンスを確認する。

## source package

`segzify` はRust crateとして配布できるよう、`Cargo.toml` の `include` で實行に必要なsource、埋込み辭書、文書、licenseを明示してゐる。fontのやうにCLIの實行に不要な大型資源はsource packageへ含めない。

release前にはclean working treeで次を實行する。

```sh
cargo package
```

これはpackageに含まれるfilesを確認し、packageされたcrateをbuildして檢證する。
公開前にcrate registryのnameが利用可能であることも確認すること。

ソースからビルドする場合は、README に示す通り Git repository または source checkout から `cargo install` できる。

## 實行file容量

`segzify` はUniDicと變換dataを埋込むため、release版實行file容量を配布資源の基準値とする。
次のcommandはlocked dependenciesでrelease buildを作成し、論理容量をbyte單位で表示する。

```sh
sh scripts/measure-release.sh
```

scriptは旣定で `target/measure-release` にbuildし、`CARGO_TARGET_DIR` が指定されてゐればそのdirectoryを使う。いずれの場合もbuildと測定は同じdirectoryを使う。

測定値はtarget platform、Rust compiler、linkerにより變動する。release候補を比較する時は、同じhost・toolchainで測定し、commandの出力をrelease noteへ記錄する。
