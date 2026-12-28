# segzify Web化 backlog

## 目的

日本語文を正字・正かなづかひへ變換するWeb pageと、HTTPで利用できるMCP serverを新たに提供する。Web pageはSvelteKit、serverはRustで實裝し、Google Cloudへdeployする。GitHub ActionsでCI/CDを行ひ、SLI/SLOとRenovateを整備する。

## 前提と設計方針

- 現在のWasmを使ったWeb實裝は破毀し、實裝・設計の參考として引き繼がない。Rust CLIと變換engineは維持する。變換機能の現行契約はCLIと專門文書から確認する。
- Web pageからRust serverへ變換を依賴する。入力文は保存せず、認證・認可は設けない公開serviceとする。
- Web APIとMCP toolは同じRust變換engineを呼び出し、結果を一致させる。
- 主な利用者は本人一人で、access量は少ないものとする。大規模trafficや高可用性を前提とした構成・運用は初囘公開の範圍外とする。
- MCPはHTTP transportを提供する。h5iの採用可否を先行調査し、MCP仕樣との適合性、保守狀況、運用上の制約を記錄してから實裝を決める。
- WebMCPをWeb pageとHTTP MCP serverへの追加機能として調査する。ChromeでのAPI提供狀況と互換性を確かめ、段階的な導入を判斷する。
- Google Cloud構成案は、SvelteKitを靜的buildし、その出力をRust serverのcontainer imageに含め、Web page・變換API・MCP endpointを一つのCloud Run serviceから配信する方式とする。scale-to-zeroを有效にし、外部HTTP Load Balancer・Cloud CDN・Cloud Storageを初期構成に含めない。trafficやdomain要件が變はった場合に追加費用と運用負荷を比較する。
- 初期SLO案は、28日閒の有效request成功率99%以上、1萬文字以下のrequestの95%を3秒以內に處理することとする。cold startを含める。request數が少ない期閒は分母と共に實測値を示し、sample不足を明記する。運用開始後のtrafficと費用を見て見直す。

## Backlog

### 1. 要件・技術調査（P0: 實裝着手前）

- [x] 變換APIの契約を定める。入力、出力、旣存reportの扱ひ、error形式、文字數上限、HTTP statusを明文化する。[API仕樣](docs/api.md)
- [x] h5iを小さなspikeで評價する。HTTP transportとMCP protocol、Rustとの統合、竝行request、error handling、logging、dependencyの保守狀況を確認する。採用しない場合は理由と代替案を記錄する。[技術決定](docs/adr-0003-server-stack.md)。crates.ioにpackageがなく、公開Git sourceのAxum featureもworkspace manifestの解決に失敗したため採用しない。
- [x] WebMCPの一次資料を調査し、Chromeの對應狀況、API/permission要件、利用できるMCP toolの公開方法、未對應browserでの擧動を記錄する。WebMCPは對應browserでのみ登錄し、それ以外では通常UIを提供する。
- [x] 一人利用・少量trafficを想定し、Cloud Run一service構成とCloud Storage/CDN構成の費用を公式pricingとquotaで比較する。run.appのHTTPS endpointで開始し、custom domainが必要になった場合はdomain mapping等の費用と制約を比較する。[費用方針と一次資料](docs/deployment.md#費用とquotaの考へ方)
- [x] SLIの計測元、4xx/5xxの分類、latencyの計測境界、SLOの通知條件を決める。[SLI/SLO](docs/operations.md)

### 2. RepositoryとRust serverの基盤（P1: 初囘公開必須）

- [x] Wasmを使ったWeb實裝を撤去し、Rust CLIと變換engineを維持したまま、SvelteKit appとRust serverの新しいdirectory/crate構成を作る。CLIと變換engineの旣存契約を壞さない境界を定める。
- [x] Rust HTTP serverを作り、health/readiness endpoint、graceful shutdown、設定値、構造化logを整備する。
- [x] 變換APIを實裝する。入力長・request body上限、timeout、過大requestへの應答を設け、本文をlogや永續storageへ記錄しない。
- [x] h5iの調査結果に基づきMCP serverを實裝する。MCP toolは日本語文の變換を提供し、HTTP transport上で初期化、tool list、tool call、errorを扱ふ。
- [x] MCP endpointを認證なしで公開する前提に合はせ、rate limitまたは同等の濫用抑制、最大入力長、接續・request timeoutを設定する。
- [x] Rust unit/integration testsで、變換結果、report、MCP protocol、error、境界値、同時requestを確認する。

### 3. Web pageとDesign System（P1: 初囘公開必須）

- [x] SvelteKit projectを新規に作り、靜的配信に適したbuild/deployment設定を行ふ。
- [x] Material Design 3を視覺・interactionの基準として採用し、色、typography、spacing、focus、form、button、responsive layoutを定義する。
- [x] `DESIGN.md`を作成する。designmd.aiの考へ方を參考に、systemの目的、design token、componentの使ひ分け、accessibility、實裝規約を記す。
- [x] 一畫面の變換UIを作る。入力、變換開始、結果表示、copy、入力消去、處理中・空・errorの狀態を提供する。
- [x] 入力上限とrequest errorを利用者に明示し、keyboard操作、screen reader向けlabel/status、十分なcontrastを確保する。
- [x] （P2）WebMCPの調査結果が採用に足る場合、對應browserで變換toolを公開する。WebMCP未對應時も通常のWeb UIは同じ機能を使へる。
- [x] SvelteKitのformat、lint、type check、buildと、主要UI狀態のtestを整備する。

### 4. Google Cloud deploymentと運用（P1: 初囘公開必須）

- [x] Cloud Run service、Artifact Registry、IAM、budget alertをInfrastructure as Codeで定義する。專用staging serviceは初囘構成に必須とせず、Cloud Runのrevisionで事前確認する。minimum instancesを0、maximum instancesを初期値1とし、費用とlatencyを見て調整する。
- [x] GitHub ActionsからWorkload Identity FederationでGoogle Cloudへ接續し、長期固定鍵をrepository secretに置かずにdeployする。
- [x] PRでRust、SvelteKit、IaC、GitHub Actionsの檢査を行ふ。mainへの統合後、Cloud Runにtrafficを割り當てないcandidate revisionをdeployしてsmoke testを行ひ、承認後にproduction trafficを切り替へる。
- [x] SvelteKit靜的buildのfileをRust serverから配信し、Web page・API・MCPを同一originに置く。HTTPS、cache、release切替を設定する。
- [x] readiness確認後にtrafficを切り替へ、deploy失敗時に以前のrevisionへ戾せる運用を整備する。
- [x] Cloud Monitoringに有效request成功率とlatencyのSLI、SLO、dashboardを設定する。目標は28日閒の成功率99%以上、1萬文字以下のrequestの95%を3秒以內に處理することとし、cold startを含める。sample數を倂記し、sample不足時は達成・未達を斷定しない。
- [x] 少量trafficに見合ふalertを設定する。deploy smoke testの失敗と繼續的な5xxを通知し、sampleが少ないrequest率に依存するburn-rate alertは初囘構成では設けない。
- [x] Cloud Runの5xx、request latency、instance、resource使用量を觀測し、user textを含まないlog方針を確認する。
- [x] deploy、rollback、alert、障礙切分けのrunbookを作成する。

### 5. Dependency更新と文書（P1: 初囘公開必須）

- [x] Renovateを設定し、Cargo、npm、GitHub Actions、IaC provider/moduleの更新を檢知する。
- [x] lockfileを更新に含め、dependency種別ごとにgroupingと更新頻度を定める。major更新はPRを分け、自動mergeはCI成功と更新範圍が小さいpatch/minorに限定する。
- [x] READMEにWeb利用法、MCP接續法、公開endpointの制約、變換の限界、開發・deploy手順を記す。
- [x] 旣存のWebAssembly試作に關する說明や手順を整理し、新しいWeb/MCP運用と混同しない狀態にする。

## 完了條件

- 公開Web pageで日本語文を變換でき、主要なloading/error狀態とaccessibilityを備へてゐる。
- Rust serverがHTTP MCP clientから變換toolとして利用でき、認證なしの公開を前提としたrequest制限を備へてゐる。
- WebMCPの採否と根據が文書化されてゐる。採用時は未對應環境でも通常のWeb UIが利用できる。
- GitHub ActionsがPRのCIと、Google Cloudへの再現可能なCDを行ふ。
- SLI/SLO、dashboard、alert、rollback手順が利用可能である。
- Renovateが主要dependencyを監視し、更新PRにCIが適用される。

## Repository外の公開作業

- [x] `CLOUDSDK_ACTIVE_CONFIG_NAME=c4se`で設定されたGoogle Cloud project `c4se-197915`をdeployment targetにする。
- [ ] Billingを確認し、OpenTofu state bucketを作り、OpenTofu applyを實施する。
- [ ] `GCP_PROJECT_ID`等のGitHub repository variablesと`production` environmentのrequired reviewerを設定する。
- [ ] 初囘deploy後にWeb page、HTTP MCP client、Monitoring SLO/dashboard/alert、budget通知を實際のprojectで確認する。
