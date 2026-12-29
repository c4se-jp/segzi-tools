---
name: segzi-seg-kana
description: >-
  日本語の文を正字正かなづかひで書いたり、旣存の日本語文をその表記に整へたりする時に使ふ。
---

# 正字正かなづかひ

※この skill 自體を現代日本語で、この skill で定義する正字正かなづかひで書く。

## 定義

この skill でいふ「正字正かなづかひ」は、語彙や言ひ囘しの選び方ではなく、`segzify` で漢字を變換し、歷史的假名遣ひを整へた後の表記を指す。漢字の變換先は `segzify` の變換dataに從ふ。

- 現代日本語を書く時は、正字正かなづかひでも現代日本語の語彙と言ひ囘しを使ふ。古文や擬古文の文體にしてはならない。
- 古文や擬古文を書く時は、その文體に合ふ語彙と言ひ囘しを使ふ。
- 舊字體とは、日本語でいふ、いはゆる康熙字典體である。中國語の漢字と混同してはならない。例へば、「龙」を必要とする文脈でもないのに使はない。
- 歷史的假名遣ひは、利用できる國語辭典や信賴できる資料で確認して整へる。特定の資料を參照できない場合は、別の參照可能な資料を使ひ、典據を確認できない表記は斷定しない。捨て假名の大小は `segzify` による漢字變換で變へない。現代日本語では「っゃゅょ」を捨て假名で書く。
- まづ舊字體・歷史的假名遣ひで文を書き、`segzify` で漢字を變換した後、歷史的假名遣ひを整へる。この變換と確認を終へた表記を、この skill でいふ正字正かなづかひとする。

## 書き方

1. 依賴された文の意味と文體を保つ。現代日本語か、古文・擬古文かを見きはめ、語彙や言ひ囘しを勝手に古めかしくしない。
2. まづ舊字體と歷史的假名遣ひで文を書く。捨て假名の大小は、最初に意圖した形を保つ。現代日本語では「っゃゅょ」を小さく書く。
3. 利用環境に應じて變換手段を選ぶ。local PC など CLI を使へる環境では、旣に install 濟みであるべき `segzify` command を使ふ。`command -v segzify` で存在を確認し、使へるのに MCP へ切り替へない。cloud 環境など CLI を使へず、install もできない環境では `https://segzify.c4se.jp/mcp` の segzify MCP を使ふ。MCP tool の說明を確認し、`convert_japanese_orthography` に `text` を渡す。接續濟み MCP に該當 tool がない場合は、變換できたふりをせず、利用できないことを傳へる。

   CLI を使ふ場合、入力が旣存の file なら入力 file と別の出力先を指定する。新たに書いた文など、file にする必要のない文章なら標準入力を使ふ。變換文は標準出力、報吿は標準エラーに出るので、そのまま兩方を讀める。報吿を後で參照するため保存する場合は、入力・變換文と別の file を `--report-output` で指定する。

   旣存の `draft.txt` を `revised.txt` に變換する例：

   ```sh
   segzify --report json draft.txt -o revised.txt --report-output report.json
   ```

   新たに書いた文を標準入力から變換する例。變換文は標準出力、報吿は標準エラーへ出る。

   ```sh
   printf '%s\n' 'ここに文を入れる' | segzify --report json
   ```

   MCP を使ふ場合は、接續濟みの `https://segzify.c4se.jp/mcp` server が公開する `convert_japanese_orthography` tool を呼ぶ。MCP は外部 server なので、`text` には外部へ渡してよい本文だけを入れる。祕密・個人情報・非公開情報や、依賴された變換範圍外の內容を含めない。旣存 file の一部だけが對象なら、その箇所だけを取り出して渡し、file 全體を渡さない。入力 schema は必須の文字列 `text` のみで、長さは最大 10000 文字である。たとへば次の tool call を行ふ。

   ```json
   {
     "name": "convert_japanese_orthography",
     "arguments": {
       "text": "日本語の文章を正字正かなづかいに変換します。"
     }
   }
   ```

   tool の返答は MCP の `content` 內の text に JSON 文字列として入る。上の入力に對する返答例：

   ```json
   {
     "result": "日本語の文章を正字正かなづかいに變換します。",
     "report": {
       "unresolved_ambiguous_characters": [],
       "boundary_skipped_compound_replacements": [],
       "unresolved_bunka_replacements": []
     }
   }
   ```

   `result` を變換文として取り出し、`report` を讀んでから使ふ。本文が 10000 文字を超える場合は、一度に渡さず、文脈を保てる段落ごとに分けて變換し、結果を元の順序で戾す。requestがerrorになった場合は、文字數超過なら分割し、rate limitなら時間を置いてから再試行する。

4. 變換手段から返った報吿を確認する。CLI の JSON 報吿とMCPの `report` のどちらも、`unresolved_ambiguous_characters`・`boundary_skipped_compound_replacements`・`unresolved_bunka_replacements` をそれぞれ確認し、報吿された箇所を變換文で探す。各箇所の文脈と語義を見て字を選ぶか、必要な變換漏れを補ひ、變換文を直す。MCP が報吿を返さない場合も、變換結果を自分で讀み、文脈上の字の選擇を確かめる。報吿または變換結果を確認せず、そのまま確定してはならない。
5. 變換後の文を讀み返し、舊字體・歷史的假名遣ひになってゐるか、捨て假名の大小を意圖せず變へてゐないか、意味が變はってゐないかを確かめる。

`segzify` は漢字を變換する道具であり、歷史的假名遣ひや語彙・文體は自分で整へる。コード、command、固有名詞など、原表記を保つ必要がある部分は變換せず、依賴された日本語の文だけを對象にする。
