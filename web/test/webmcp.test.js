import assert from "node:assert/strict";
import test from "node:test";
import { registerWebMcpTool } from "../src/lib/webmcp.js";

test("registerWebMcpTool exposes a conversion tool when the API exists", () => {
  /** @type {{ name: string, inputSchema: object, execute: (input: { text: string }) => Promise<object> } | undefined} */
  let registered;
  const available = registerWebMcpTool({
    registerTool(tool) {
      registered = tool;
    },
  });

  assert.equal(available, true);
  assert.ok(registered);
  assert.equal(registered.name, "convert_japanese_orthography");
  assert.deepEqual(/** @type {{ required: string[] }} */ (registered.inputSchema).required, [
    "text",
  ]);
  assert.equal(typeof registered.execute, "function");
});

test("registerWebMcpTool leaves unsupported browsers alone", () => {
  assert.equal(registerWebMcpTool(undefined), false);
  assert.equal(registerWebMcpTool({}), false);
});
