import init, { WebConverter } from "../pkg/segzify_web.js";

let converter;

async function initialize() {
  try {
    await init();
    converter = new WebConverter();
    self.postMessage({ type: "ready" });
  } catch (error) {
    self.postMessage({ type: "error", message: String(error) });
  }
}

initialize();

self.onmessage = ({ data }) => {
  if (data.type !== "convert" || !converter) return;
  try {
    self.postMessage({ type: "result", ...JSON.parse(converter.convert(data.source)) });
  } catch (error) {
    self.postMessage({ type: "error", message: String(error) });
  }
};
