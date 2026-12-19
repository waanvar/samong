import test from "node:test";
import assert from "node:assert/strict";
import { Draft } from "./src/draft.ts";

test("a failed save blocks navigation and keeps the draft available for retry", async () => {
  const draft = new Draft();
  draft.edit("keep me");
  const failures = [];
  assert.equal(await draft.flush(async () => { throw Error("disk full"); }, e => failures.push(e.message)), false);
  assert.deepEqual(failures, ["disk full"]);
  assert.ok(draft.dirty);
  assert.equal(await draft.flush(async body => { assert.equal(body, "keep me"); return "ok"; }, assert.fail), true);
  assert.equal(draft.dirty, false);
});

test("navigation waits for edits made while autosave is in flight", async () => {
  const draft = new Draft();
  draft.hash = "original";
  draft.edit("first");
  const sent = [];
  const gate = Promise.withResolvers();
  const save = async (body, hash) => {
    sent.push([body, hash]);
    return body === "first" ? gate.promise : "done";
  };
  const timer = draft.flush(save, assert.fail);
  draft.edit("second");
  const navigate = draft.flush(save, assert.fail);
  assert.equal(timer, navigate);
  assert.equal(sent.length, 1);
  gate.resolve("new");
  assert.ok(await navigate);
  assert.deepEqual(sent, [["first", "original"], ["second", "new"]]);
  assert.equal(draft.hash, "done");
  assert.equal(draft.dirty, false);
});
