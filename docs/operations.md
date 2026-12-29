# 運用・SLI/SLO

## Data handling

Web pageからの入力はHTTPS requestとしてRust serverへ送信します。serverは入力を永續保存せず、application logにも出しません。構造化logは起動・停止eventだけを記錄します。Cloud Run request logにはpath、status、latencyが含まれますが、request bodyは記錄されません。

Public endpointは認證・認可を設けません。APIとMCPはbody sizeを128 KiB、文章長を10,000 Unicode code point、一instanceあたりの變換を每分120 requestに制限します。Cloud Runはscale-to-zero、maximum instances 1とし、budget alertを費用監視に使ひます。

## SLI and SLO

Cloud Monitoringのservice-level objectiveはCloud Run標準metricsから計測します。

| SLI | Initial SLO | Measurement |
| --- | --- | --- |
| 成功率 | rolling 28日で99%以上 | 2xx request / 4xx以外の全request。4xxは利用者入力error・rate limitとして除外 |
| latency | rolling 28日でrequestの95%以上が3秒以內 | Cloud Runの全HTTP request latency histogram。cold startを含む |

Latency SLIはCloud Run service單位で計測するため、靜的file/API/MCPを個別に分離せず、入力文字數別のSLOにも分けません。Cloud Monitoring dashboardではrequest數とlatencyにsample量を倂記して確認します。利用者が一人でrequest數が少ない期閒は、率やpercentileの標本が小さいことを考慮し、達成・未達だけで品質を判斷しません。burn-rate alertは設けません。

## Alerts and response

- Candidate revisionのsmoke test失敗ではproduction trafficを切り替へません。
- `production` environment承認後にtrafficをcandidateへ切り替へます。
- Cloud Monitoringは15分閒に5xxが複數囘續く場合にalertを作ります。email channelは`alert_email`を設定した場合だけ作成し、Cloud Monitoring alertへ接續します。Billing budgetの通知先はGoogle Cloud billing accountの通知設定に從ひます。
- promotionが失敗した場合、GitHub Actionsは記錄したprevious revisionへtrafficをrollbackします。
- 費用budgetはcurrent spend 50%/100%とforecasted spend 90%で通知します。通知は請求を停止しません。

復舊時は[deployment手順](deployment.md#deployとrollback)のrollback commandで以前のrevisionへtrafficを移し、Cloud Run request latency/5xx、GitHub Actions deploy log、最後に成功したrevisionを確認します。Logやissueへ利用者の入力文章を貼り付けません。
