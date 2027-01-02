# 正字關聯道具群 (seiji-tools)

正字 (舊字體とも呼ばれる) で文を書く助けになる道具群。

## segzify

`segzify` は日本語の文章を正字・正かなづかひへ變換するcommand-line toolです。現在は、或る程度は舊字・歷史的假名遣ひで書かれた文章を正字・正かなづかひに變換できます。

### 導入

[GitHub Releases](https://github.com/c4se-jp/segzi-tools/releases/latest) から利用環境に合ふarchiveをdownloadして展開し、同梱した `segzify` (Windowsでは `segzify.exe`) を `PATH` の通ったdirectoryへ置いてください。

### command-lineで使ふ

標準入力から讀み、變換結果を標準出力へ書く例:

```sh
printf '國語を学ぶ\n' | segzify
```

```text
Usage: segzify [OPTIONS] [INPUT]

Arguments:
  [INPUT]
          變換するUTF-8 text file。省略した時は標準入力から讀みます。

Options:
  -o, --output <OUTPUT>
          變換結果の出力先file。省略した時は標準出力へ書きます。--checkとは倂用できません。

      --report <REPORT>
          變換情報の形式。 --report-outputを指定し--reportを省略した時にはtext形式で出力します。

          Possible values:
          - text: 人が讀む形式で出力します。
          - json: JSON形式で出力します。
          - none: 變換情報を出力しません。

      --report-output <REPORT_OUTPUT>
          變換情報の出力先file。省略した時は標準error出力へ書きます。 --reportを省略した時はtext形式で出力します。--report noneを指定してゐれば出力しません。

      --check
          變換結果を出力せず、入力が既に正字・正かなづかひであるか檢査します。正字・正かなづかひでなければ終了statusを1とします。

      --fail-on-unresolved
          變換先が一つに定まらない字や、置換を見送った語句があれば終了statusを2とします。

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

### Web pageで使ふ

[segzify](https://segzify.c4se.jp/)

### MCP clientで使ふ

MCP clientにStreamable HTTP serverとして `https://segzify.c4se.jp/mcp` を登錄してください。`convert_japanese_orthography` toolへ `text` を渡すと、變換結果と、變換先が一つに定まらない字や置換を見送った語句の情報が返ります。

### WebMCP

ChromeがWebMCP APIを提供する場合、Web pageは同じ變換機能をbrowser toolとして登錄します。APIがないbrowserでは通常のWeb UIを使へます。WebMCPはsecure contextを要する試驗的なbrowser機能で、Chromeでの提供狀況に依存します。

## segzi-seg-kana skill

### Codex

Codex CLIの組込み `$skill-installer` を使ひ、GitHub repository內のskillを導入できます。Codex CLIで次の依賴をします。

```text
$skill-installer
Install the skill from c4se-jp/segzi-tools at .agents/skills/segzi-seg-kana for my user.
```

導入後は `/skills` から選ぶか、`$segzi-seg-kana` と指定して使ひます。

### Claude Code

GitHub CLIのpreview command `gh skill install` で導入できます。

```sh
gh skill install c4se-jp/segzi-tools .agents/skills/segzi-seg-kana/SKILL.md --agent claude-code --scope user --allow-hidden-dirs
```

導入後は新しいsessionを開始し、`/segzi-seg-kana` と指定して使ひます。

## Font

[font/](font/)

## CONTRIBUTING

[CONTRIBUTING](.github/CONTRIBUTING.md)
