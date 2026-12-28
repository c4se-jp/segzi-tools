# Google Cloud deployment

## 構成

SvelteKitを靜的buildし、Rust serverと同じcontainer imageへ入れます。Cloud Run一serviceがWeb page、`/api/convert`、`/mcp`を同一originで配信します。Cloud Runはminimum instances 0、maximum instances 1です。Cloud Storageの靜的site、Cloud CDN、外部HTTP Load Balancer、custom domain、専用staging serviceは初回構成に含めません。独自domainが必要になった場合、Cloud Run domain mapping等の費用・制約を再確認してください。

Cloud Runは `run.app` のHTTPS URLで公開され、認證・認可はありません。request bodyは最大128 KiB、文章は最大10,000文字です。變換API/MCP toolは一instanceで毎分120件まで受け付けます。入力文章は永續保存せず、application logにも出しません。

## 費用とquotaの考へ方

少量trafficでは、minimum instances 0のCloud Run一serviceにWeb page・API・MCPをまとめる構成が自然です。request-based billingなら、requestのない時間はinstanceを常時起動せずに済みます。Cloud Runは`run.app`のHTTPS URLも提供するため、最初からcustom domainや外部HTTP Load Balancerを追加する必要もありません。

Web pageだけをCloud Storageへ分離しても、APIとMCPのためCloud Runは必要です。HTTPSのcustom domainでCloud Storageを配信するには外部Application Load Balancer等も要り、低trafficでは別service・設定・請求項目を増やす利點が小さいため、この構成では一containerにまとめます。Cloud Monitoring、Artifact Registry、OpenTofu state用bucketにも使用量に應じた費用が發生し得るため、budget alertを使ひます。budget alertは支出を停止しません。

靜的fileのうちhash付き`/_app/immutable/` assetは一年間cacheし、HTMLは`no-cache`で毎囘再檢證させます。releaseを切り替へても古いpageが新しいasset名を要求しないよう、SvelteKitのhash付きasset名を使ひます。

金額はregion、request量、containerの稼働時間、egressによって異なるため固定額を見積らず、Cloud Runを一instanceまでに制限し、最初の一か月の實測から見直します。料金・quotaの一次資料は[Cloud Run料金](https://cloud.google.com/run/pricing)、[Cloud Storage料金](https://cloud.google.com/storage/pricing)、[Cloud CDN料金](https://cloud.google.com/cdn/pricing)、[Cloud Load Balancing料金](https://cloud.google.com/vpc/network-pricing#lb)、[Cloud Run quotas](https://cloud.google.com/run/quotas)です。

## 初囘bootstrap

Google Cloud projectでbillingを有効にし、OpenTofuを實行するGoogle identityにCloud Run、Artifact Registry、IAM、Cloud Monitoringを設定できる権限を付與します。費用警告もOpenTofuで作る場合は、billing budgetを作成できる権限も必要です。

OpenTofu state用のGCS bucketを一度作成します。bucket名はproject內で一意にしてください。

```sh
export CLOUDSDK_ACTIVE_CONFIG_NAME="c4se"
PROJECT_ID="$(gcloud config get-value project)"
REGION="$(gcloud config get-value compute/region)"
STATE_BUCKET="${PROJECT_ID}-segzify-tofu-state"

gcloud auth application-default login
gcloud storage buckets create "gs://${STATE_BUCKET}" \
  --project "$PROJECT_ID" \
  --location "$REGION" \
  --uniform-bucket-level-access
gcloud storage buckets update "gs://${STATE_BUCKET}" --versioning
```

OpenTofuのbackendを初期化し、Google Cloud資源を作ります。

```sh
tofu -chdir=infra/tofu init \
  -backend-config="bucket=${STATE_BUCKET}" \
  -backend-config="prefix=segzify/prod"
tofu -chdir=infra/tofu apply \
  -var="project_id=${PROJECT_ID}" \
  -var="region=${REGION}" \
  -var="billing_account_id=000000-000000-000000" \
  -var="billing_currency_code=JPY" \
  -var="monthly_budget_units=1000" \
  -var="alert_email=you@example.com"
```

`billing_account_id`と`alert_email`は任意です。billing currencyと警告金額は自身のbilling accountに合はせてください。Billing budgetは支出を止めるhard capではなく、閾値の通知です。budget resourceを作らない場合は、その二つのvariableを省略できます。

初囘apply時のCloud Run serviceはGoogleのhello containerで作られます。GitHub ActionsのWorkload Identity Federationを設定してmainへ統合すると、candidate revisionのhealth・Web・APIを檢査してからproductionへ切り替へます。

OpenTofu outputsから、GitHub repository variablesに次を設定します。

```sh
tofu -chdir=infra/tofu output -raw workload_identity_provider
tofu -chdir=infra/tofu output -raw deploy_service_account
```

- `GCP_PROJECT_ID`: Google Cloud project ID（省略時 `c4se-197915`）
- `GCP_REGION`: Cloud Run / Artifact Registry region（省略時 `asia-northeast1`）
- `GCP_WIF_PROVIDER`: `workload_identity_provider` output
- `GCP_DEPLOY_SERVICE_ACCOUNT`: `deploy_service_account` output

GitHub repository settingsで`production` environmentを作り、required reviewerを設定してください。Workload Identity Providerは`c4se-jp/segzi-tools`の`main` branchだけを許可します。長期credentialやservice account keyはGitHubへ保存しません。

## Deployとrollback

mainへのpushでGitHub ActionsがDocker imageをbuildし、SHA tagでArtifact Registryへpushします。新しいCloud Run revisionはproduction trafficなしで起動し、`/healthz`、`/readyz`、Web page、`/api/convert`、MCP initialize・tool list・tool callをsmoke testします。production environmentの承認後にcandidateへtrafficを移します。

promotion jobが失敗した場合は、前のrevisionへ自動でtrafficを戻します。手動で戻す場合は次を使ひます。

```sh
gcloud run services update-traffic segzify \
  --project "$PROJECT_ID" \
  --region "$REGION" \
  --to-revisions "REVISION_NAME=100"
```

Cloud Runのrevision一覧は `gcloud run revisions list --service segzify --region "$REGION"` で確認できます。
