# HTTP API

Web APIとMCP toolは、同じRust變換engineを呼び出す。request本文や變換結果は保存せず、application logにも出力しない。

## `POST /api/convert`

`Content-Type: application/json`で、次のbodyを送る。

```json
{"text":"国語を学ぶ"}
```

成功時はHTTP 200で、`result`に變換結果、`report`に變換先が一つに定まらない字や置換を見送った語句の情報を返す。

```json
{
  "result": "國語を學ぶ",
  "report": {
    "unresolved_ambiguous_characters": [],
    "boundary_skipped_compound_replacements": [],
    "unresolved_bunka_replacements": []
  }
}
```

入力はUnicode code pointで10,000文字まで、request bodyは128 KiBまで。APIとMCP toolを合はせ、Cloud Run instanceごとに一分120 requestまで受け付ける。

| HTTP status | 意味 | body |
| --- | --- | --- |
| 200 | 變換成功 | `result`と`report` |
| 400 | JSONが不正 | `{"error":"…"}` |
| 413 | bodyが128 KiBを超過、または入力が10,000文字を超過 | `{"error":"…"}` |
| 415 | `Content-Type`がJSONでない | `{"error":"…"}` |
| 429 | 一分あたりのrequest上限に到達 | `{"error":"…"}` |

## MCP Streamable HTTP

`/mcp`でMCP Streamable HTTPを提供する。`convert_japanese_orthography` toolは`text`を受け取り、變換結果と`report`を返す。10,000文字超過とrate limitはtool errorとして返る。詳細は[server構成の決定](adr-0003-server-stack.md)を參照。

## Health endpoints

- `GET /health`: processがrequestを受け付けられるとHTTP 200 `ok`を返す。
- `GET /ready`: Converterの初期化を終へ、trafficを受け付けるとHTTP 200 `ok`を返す。
