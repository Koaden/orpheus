import assert from "node:assert/strict";
import { test } from "node:test";

const { listenedOn, movesTo } = await import("../../apps/orpheus/ui/js/listening.js");

const phone = { id: "phone", reached: true, playing: true };

test("the listening is on the other device that plays", () => {
  assert.equal(listenedOn(false, [phone]), "phone");
});

test("the listening is here when this device plays, or when none does", () => {
  assert.equal(listenedOn(true, [phone]), null);
  assert.equal(listenedOn(false, [{ ...phone, playing: false }]), null);
});

test("choosing where the listening already is changes nothing", () => {
  assert.deepEqual(movesTo("phone", { current: "phone", somethingHere: true }), []);
});

test("choosing this device takes the listening from the one that has it", () => {
  const moves = movesTo(null, { current: "phone", somethingHere: false });

  assert.deepEqual(moves, [["listen_here", { id: "phone" }]]);
});

test("choosing another device sends it what is listened to here", () => {
  const moves = movesTo("phone", { current: null, somethingHere: true });

  assert.deepEqual(moves, [["send_to", { id: "phone" }]]);
});

test("moving between two other devices goes through this one", () => {
  const moves = movesTo("tablet", { current: "phone", somethingHere: false });

  assert.deepEqual(moves, [
    ["listen_here", { id: "phone" }],
    ["send_to", { id: "tablet" }],
  ]);
});

test("there is nothing to send when nothing is here", () => {
  assert.deepEqual(movesTo("phone", { current: null, somethingHere: false }), []);
});
