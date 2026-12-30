# 正字關聯道具群 (seiji-tools)

正字 (舊字體とも呼ばれる) で文を書く助けになる道具群。

[その環境で利用出來る範圍內で出來る丈正字にする方法 - 兩河世界](https://scrapbox.io/yuraru/%E3%81%9D%E3%81%AE%E7%92%B0%E5%A2%83%E3%81%A7%E5%88%A9%E7%94%A8%E5%87%BA%E4%BE%86%E3%82%8B%E7%AF%84%E5%9B%B2%E5%86%85%E3%81%A7%E5%87%BA%E4%BE%86%E3%82%8B%E4%B8%88%E6%AD%A3%E5%AD%97%E3%81%AB%E3%81%99%E3%82%8B%E6%96%B9%E6%B3%95)

## segzify

`segzify` は日本語の文章を正字・正かなづかひへ變換するcommand-line toolです。辭書は實行fileに埋込まれるため、導入後に別途の辭書dataは要りません。

登錄された動詞は活用形も正規化します。「`思います` → `思ひます`」「`植える` → `植ゑる`」などを扱ひ、音便は保存します。對象範圍とdataの保守方法は[動詞の活用と正かなづかひ](docs/verb-kana.md)を參照してください。

變換の順序、語境界の扱ひ、報吿と限界は[正字・正かなづかひ變換のalgorithm](docs/conversion-algorithm.md)を參照してください。

### 導入

[GitHub Releases](https://github.com/c4se-jp/segzi-tools/releases/latest) から macOS（Apple Silicon）・Linux・Windows 向けの實行ファイルを取得できます。
對應するアーカイブを展開し、同梱の `segzify`（Windows では `segzify.exe`）を `PATH` の通ったディレクトリへ置いてください。Rust の導入は不要です。

Rust 1.98.1以降を用意して、Git repositoryからinstallできます。

```sh
cargo install --git https://github.com/c4se-jp/segzi-tools.git --locked
```

cloneしたworking treeからinstallする場合:

```sh
cargo install --path . --locked
```

對應環境、公開手順、實行ファイルの容量の測り方は[配布と資源計測](docs/distribution.md)を參照してください。

### 使用法

標準入力から讀み、變換結果を標準出力へ書きます。reportは旣定では出力せず、`--report text` 又は `--report json` を指定すると標準errorへ書きます。

```sh
printf '国語を学ぶ\n' | segzify
```

Vimでは `:%!segzify` で變換できます。

### Web pageとMCP server

Web pageはSvelteKit、HTTP APIとMCP serverはRustで實裝してゐます。Web pageから送信した文章はserverで變換し、永續保存やlog出力はしません。

Rust 1.98.1以降、Node.js 22.17以降とnpmを用意します。開發時はserverとSvelteKitを別々のterminalで起動します。

```sh
cargo run -p segzify-server
```

```sh
cd web
npm ci
npm run dev
```

Viteの開發serverが `/api` requestをRust serverへproxyします。Rust serverが未起動なら、Web pageは表示できますが變換requestは失敗します。

本番用static fileは `cd web && npm run build` で作成します。Docker imageにstatic fileとRust serverを同梱し、同一originの `/`、`/api/convert`、`/mcp` として配信します。Google Cloudへの初囘bootstrapとdeployは[deploy手順](docs/deployment.md)を參照してください。

MCP Streamable HTTP endpointは `/mcp` です。`convert_japanese_orthography` toolは `text` を受け取り、變換結果とreportを返します。認證・認可は設けてゐません。入力は最大10,000文字、request bodyは最大128 KiBで、變換requestは一instanceあたり每分120件までです。

APIとerror statusの詳細は[HTTP API仕樣](docs/api.md)を參照してください。

ChromeがWebMCP APIを提供する場合、pageは同じ變換機能をbrowser toolとして登錄します。APIがないbrowserでは通常のWeb UIを使へます。WebMCPはsecure contextを要する試驗的なbrowser機能で、Chromeでの提供狀況に依存します。

變換結果は必ずしも正確ではありません。reportも誤變換や未變換を網羅しないため、原文と照合してください。

`cd web && npm run check` はSvelte/JavaScriptの型とa11y檢査、`npm test` はWeb API clientのunit test、`npm run format:check` と `npm run lint` は整形とlintを行ひます。

### CLIの詳細

input/output fileとreportの出力先を指定する例（`--report-output` のみを指定した場合はtext形式です）:

```sh
segzify original.txt --output converted.txt --report json --report-output report.json
```

旣存fileがすでに變換濟みかを調べるには `--check` を使います。差分があれば終了status 1となり、標準出力には書きません。

```sh
segzify --check original.txt
```

曖昧な字、文化廳「同音の漢字による書きかへ」に由來する自動置換しない候補（`candidate`）、または語境界のため見送った熟語置換をerrorにするには、`--fail-on-unresolved` を追加します。熟語が一つの解析語の一部分に當たる場合は、變換せず `boundary_skipped_compound_replacements` に候補を報吿します。熟語の途中に語境界があり、前後のいづれかが語境界と一致しない場合は報吿しません。`candidate` は檢討濟みの分類であり、檢討待ちではありません。入力文脈での採否を利用者が確認するため、`unresolved_bunka_replacements` に報吿します。分類と保守の方針は[文化廳置換表の保守](docs/bunka-replacement-review.md)を參照してください。

この場合の終了statusは 2です。`--check` と同時ならstatusはbitwise ORされます。usage errorは64、input讀取失敗は66、初期化失敗は70、output書込失敗は74です。

## Font

[font/](font/)

## CONTRIBUTING

[CONTRIBUTING](.github/CONTRIBUTING.md)
