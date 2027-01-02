# CONTRIBUTING

## 識別子名

以下の語を識別子名に使ふ際には、segsyoxafu を參考に以下の綴りで書く。

- 正かなづかひ: seg-kanazukahi
- 正字: segzi
- 舊字: kuizi

## 開發環境

Rust 1.98.1以降、Node.js 22.17以降とnpmを用意します。`segzify` は埋込み辭書のbuild時に辭書資源を必要とします。

### Web pageとMCP server

Rust serverとSvelteKitの開發serverを別々のterminalで起動します。

```sh
cargo run -p segzify-server
```

```sh
cd web
npm ci
npm run dev
```

Viteの開發serverが `/api` requestをRust serverへproxyします。Rust serverが起動してゐないなら、Web pageは表示できますが變換requestは失敗します。

本番用static fileは `cd web && npm run build` で作成します。Docker imageにstatic fileとRust serverを同梱し、同一originの `/`、`/api/convert`、`/mcp` として配信します。Google Cloudへの初囘bootstrapとdeployは[deploy手順](../docs/deployment.md)を參照してください。

HTTP APIとMCP endpointの仕樣は[HTTP API仕樣](../docs/api.md)を參照してください。

### 配布

GitHub Releasesへの配布手順、Rust crateの構成、實行file容量の計測方法は[配布と資源計測](../docs/distribution.md)を參照してください。

## 檢證

```sh
make test
```

Webの檢査とtestは次のcommandで實行します。

```sh
cd web
npm run check
npm test
npm run format:check
npm run lint
```
