# ADR 0003: Web/MCP serverの構成とh5i評價

- Status: Accepted
- Date: 2026-12-28

## Context

Web pageからの變換APIと、HTTPで利用するMCP Streamable HTTP endpointを一つのRust serverから提供する。主な利用者は一人で、request bodyは保存せず、認證・認可は設けない。WebMCPはbrowser固有の追加機能であり、server MCPと別のprotocol境界である。

## h5iの評價

[`nocompiler-dev/h5i`の公開README](https://github.com/nocompiler-dev/h5i/blob/main/README.md)と[workspace manifest](https://github.com/nocompiler-dev/h5i/blob/main/Cargo.toml)、[`h5i-app` manifest](https://github.com/nocompiler-dev/h5i/blob/main/crates/h5i-app/Cargo.toml)、[`h5i-app-http` manifest](https://github.com/nocompiler-dev/h5i/blob/main/crates/h5i-app-http/Cargo.toml)を調査した。2026-12-28時點でrepositoryのmainは2026-12-15に更新されてゐるが、`cargo info h5i-app@0.5.8`はcrates.io上のpackageを見つけられなかった。source内の`h5i-app`はRust application kernelをLean 4で證明するframeworkで、verified HTTP/1.1 parser/server、JSON kernel routes、optional Axum integrationを備へる。MCP Streamable HTTP transportやMCP server SDKは提供しない。Axum integrationは`h5i-app-http`の`axum` featureであり、依存sourceではPostgreSQL featureも有効になる。

公開main commit [`2b2e80c`](https://github.com/nocompiler-dev/h5i/commit/2b2e80cb14f5464f45bd417587c446a156b3e5d7)を一時spikeでcompileした。`axum` featureを有効にすると、`h5i-app-server`がworkspace dependencyから`default-features = false`をoverrideしようとしてmanifest解決に失敗した。さらにGit dependencyとしての直接導入でも同じworkspace package群を解決できなかった。statelessな文章變換APIにMCP transportがないことと、Lean kernel・PostgreSQLを含むapp frameworkが余分な境界になることを踏まへ、初回serverには採用しない。MCPのHTTP transportは`rmcp`とAxumで實裝する。

## Decision

- SvelteKitは靜的buildし、Rust server containerに同梱する。
- RustはAxumで`/api/convert`、MCP SDK `rmcp`でStreamable HTTPの`/mcp`を提供する。二つの入口は同じ`Converter`を呼び出す。
- `rmcp`のstateless transportを使ひ、MCP sessionを永續化しない。initialize handshakeを持つ最新revision `2025-11-25`までをadvertiseする。`2026-07-28`はinitializeを廢し、per-request metadataへ移行したため、初回serverではadvertiseしない。
- WebMCPはsecure contextかつ`navigator.modelContext.registerTool`があるbrowserでだけ登録し、その他のbrowserは通常のWeb UIを使ふ。
- Cloud Run一serviceで同一originから配信し、認證・認可を導入しない。

## Consequences

- Streamable HTTPのprotocol lifecycleとtool schemaは`rmcp`へ委ねる。
- stateless MCP clientはinstance間のsession affinityやsession storeを要しない。
- `2026-07-28`を要求するclientは接續できない。stateless serverで新protocolのper-request metadata要件を實裝する場合に再評價する。
- h5iを使はない理由とsource-level評價を記錄した。crateのcompile試驗はnetwork制限のため未完了である。
