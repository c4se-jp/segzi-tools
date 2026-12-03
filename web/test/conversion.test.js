import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import init, { WebConverter } from "../pkg/segzify_web.js";

test("Wasm變換結果と報吿がCLIに一致する", async () => {
  const wasm = await readFile(new URL("../pkg/segzify_web_bg.wasm", import.meta.url));
  await init({ module_or_path: wasm });
  const converter = new WebConverter();
  const fixture = JSON.parse(
    await readFile(new URL("../../tests/fixtures/mixed-conversion.json", import.meta.url), "utf8"),
  );
  for (const input of [fixture.input, "国語を学ぶ。思います。", ""]) {
    const cli = spawnSync("cargo", ["run", "--quiet", "--locked", "--", "--report", "json"], {
      cwd: new URL("../..", import.meta.url),
      input,
      encoding: "utf8",
    });
    assert.equal(cli.status, 0, cli.stderr);
    const result = JSON.parse(converter.convert(input));
    assert.equal(result.output, cli.stdout);
    assert.deepEqual(result.report, JSON.parse(cli.stderr));
  }
  converter.free();
});
