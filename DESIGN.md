# segzify Design System

## 目的

正字・正かなづかひへの變換に集中できる、靜かで讀みやすい日本語UIを作る。Material Design 3 (Material 3) の色役割、typography、shape、accessibility、responsive layoutを設計基準とし、Svelteで必要なcomponentだけを實裝する。Googleのcomponent libraryへの依存は加へず、Material 3の考へ方をCSS tokenとHTML semanticに反映する。

## Design principles

- 文章の入力と結果を同じ重さで見せ、操作は一つの主buttonへ集約する。
- 原文を勝手に消したり、結果を原文へ上書きしたりしない。
- 變換中、成功、失敗、候補なし、候補ありを畫面readerにも通知する。
- 入力の永續保存を行はず、page上でその方針と文字數上限を示す。
- 動きや裝飾より、文字の讀みやすさとkeyboard操作を優先する。

## Tokens

`web/src/app.css`をtokenの正本とする。Material 3のsystem roleに合はせ、色をcomponentへ直接書かず、CSS custom propertyで參照する。

| Token                                     | Value     | Usage                     |
| ----------------------------------------- | --------- | ------------------------- |
| `--md-sys-color-primary`                  | `#4b5d7a` | 主button、brand           |
| `--md-sys-color-primary-hover`            | `#394a66` | hover中の主button         |
| `--md-sys-color-on-primary`               | `#ffffff` | primary surface上の文字   |
| `--md-sys-color-on-surface`               | `#1b1b21` | 標準文字                  |
| `--md-sys-color-primary-container`        | `#d7e2ff` | candidate count、補助强調 |
| `--md-sys-color-surface`                  | `#f7f7fa` | page background           |
| `--md-sys-color-surface-container`        | `#eeedf2` | 結果・report surface      |
| `--md-sys-color-surface-container-lowest` | `#ffffff` | textareaとcard            |
| `--md-sys-color-outline`                  | `#777780` | 入力field border          |
| `--md-sys-color-focus`                    | `#7289b0` | keyboard focus indicator  |
| `--md-sys-color-success`                  | `#56835b` | privacy status indicator  |
| `--md-sys-color-error`                    | `#b3261e` | errorと入力上限           |

Shapeはsmall `8px`、medium `14px`、large `20px`、full pillを使ふ。Spacingは4px刻みを基本とし、component內部は8/12/16px、section閒は24/32/48pxを使ふ。日本語fallback font stackはOS標準を使ひ、外部fontをdownloadしない。

## Components

- **Top bar:** wordmarkと入力を保存しない旨を表示する。
- **Converter card:** desktopでは原文・結果を2 column、狹い畫面では縱に積む。
- **Text field:** 常時labelを表示し、文字數・上限・help textを關聯づける。
- **Primary button:** 變換を開始する唯一のprimary action。空欄、上限超過、request中はdisabled。
- **Status:** `role="status"` と `aria-live="polite"` を使ふ。失敗は`role="alert"`で示す。
- **Report group:** 曖昧字、語境界で見送った熟語、自動置換しない候補を別々のheading下に列擧する。

## Accessibility and responsive behavior

- All actions work by keyboard; focus indicator is visible and never removed.
- Text, border, button, disabled, error colors must retain sufficient contrast; color alone never communicates state.
- Every field has a visible label. Status and report updates are available to assistive technology.
- At 48rem or narrower, columns become a single column. At 32rem, header and supporting text tighten without horizontal scrolling.
- Respect reduced motion; current UI does not require animation.

## Implementation rules

- Keep semantic HTML; use native `textarea` and `button` rather than custom interactive divs.
- Keep API calls in `web/src/lib/api.js`, WebMCP feature detection in `web/src/lib/webmcp.js`, and page state in the route component.
- Do not store input or results in localStorage, analytics, or logs.
- Add new color and shape choices to tokens before using them in a component.
- Treat Material 3 as the design reference; avoid mixing in a second design system.

## Reference

- [Design Systems for AI Coding](https://designmd.ai/)
- [Material Design 3](https://m3.material.io/)
- [WebMCP documentation](https://developer.chrome.com/docs/ai/webmcp?hl=ja)
