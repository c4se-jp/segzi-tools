import "./style.css";

const source = document.querySelector("#source");
const output = document.querySelector("#output");
const button = document.querySelector("#convert");
const status = document.querySelector("#status");
const report = document.querySelector("#report");
const worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
let ready = false;
let submitted = "";

function showReport(data) {
  report.replaceChildren();
  const groups = [
    [
      "曖昧な字",
      data.unresolved_ambiguous_characters.map(
        (item) => `${item.character}（${item.count}件）：${item.candidates.join("、")}`,
      ),
    ],
    [
      "語境界のため見送った熟語",
      data.boundary_skipped_compound_replacements.map(
        (item) => `${item.source} → ${item.target}（${item.count}件）`,
      ),
    ],
    [
      "自動置換しない候補",
      data.unresolved_bunka_replacements.map(
        (item) => `${item.source} → ${item.target}（${item.count}件）`,
      ),
    ],
  ];
  for (const [title, entries] of groups) {
    const heading = document.createElement("h3");
    heading.textContent = title;
    const list = document.createElement("ul");
    for (const entry of entries.length ? entries : ["なし"]) {
      const item = document.createElement("li");
      item.textContent = entry;
      list.append(item);
    }
    report.append(heading, list);
  }
}

worker.onmessage = ({ data }) => {
  if (data.type === "ready") {
    ready = true;
    button.disabled = false;
    button.textContent = "變換";
    status.textContent = "準備ができました。";
  } else if (data.type === "result") {
    button.disabled = false;
    output.value = data.output;
    showReport(data.report);
    status.textContent =
      source.value === submitted
        ? "變換しました。"
        : "變換中に原文が變はりました。結果は變換開始時の原文に對するものです。";
  } else if (data.type === "error") {
    button.disabled = !ready;
    status.textContent = `error: ${data.message}`;
  }
};

worker.onerror = () => {
  ready = false;
  button.disabled = true;
  status.textContent = "變換器を讀み込めませんでした。pageを再讀込してください。";
};

button.addEventListener("click", () => {
  submitted = source.value;
  button.disabled = true;
  status.textContent = "變換中…";
  worker.postMessage({ type: "convert", source: submitted });
});
