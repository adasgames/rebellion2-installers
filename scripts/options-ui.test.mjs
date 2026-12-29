import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

const template = readFileSync(
  new URL("../launcher/ui/options.html", import.meta.url),
  "utf8",
);
const script = template
  .match(/<script>([\s\S]*?)<\/script>/)[1]
  .replaceAll("@@ACT@@", "https://launcher.invalid/act");

function optionsDialog(audio = true) {
  const elements = new Map();
  for (const id of [
    "launcher-options",
    "launcher-options-form",
    "graphics-api",
    "disable-videos",
    "options-error",
    "options-save",
    ...(audio ? ["audio-backend"] : []),
  ]) {
    const element = {
      value: "",
      checked: false,
      textContent: "",
      disabled: false,
      open: false,
      listeners: {},
      addEventListener(name, listener) {
        this.listeners[name] = listener;
      },
      focus() {},
      showModal() {
        this.open = true;
      },
      close() {
        this.open = false;
      },
    };
    elements.set(id, element);
  }
  const window = { location: { href: "" } };
  const document = {
    getElementById: (id) => elements.get(id) ?? null,
    querySelector: () => elements.get("launcher-options").open ? elements.get("launcher-options") : null,
    addEventListener() {},
  };
  vm.runInNewContext(script, { window, document });
  return { elements, window };
}

test("opening options restores saved selections and clears a stale checkbox", () => {
  const { elements, window } = optionsDialog();
  window.rebOpenOptions("vulkan", "pipewire", true, "");
  assert.equal(elements.get("graphics-api").value, "vulkan");
  assert.equal(elements.get("audio-backend").value, "pipewire");
  assert.equal(elements.get("launcher-options").open, true);
  assert.equal(elements.get("disable-videos").checked, true);
  window.rebOptionsSaved("");
  window.rebOpenOptions("vulkan", "pipewire", false, "Check settings.");
  assert.equal(elements.get("disable-videos").checked, false);
  assert.equal(elements.get("options-error").textContent, "Check settings.");
});

test("saving options submits the video opt-out with graphics and audio", () => {
  const { elements, window } = optionsDialog();
  window.rebOpenOptions("vulkan", "system", false, "");
  elements.get("disable-videos").checked = true;
  elements.get("audio-backend").value = "pipewire";
  let prevented = false;
  elements.get("launcher-options-form").listeners.submit({
    preventDefault() {
      prevented = true;
    },
  });
  assert.equal(prevented, true);
  assert.equal(
    new URL(window.location.href).searchParams.get("choice"),
    "save-options:vulkan:pipewire:true",
  );
  assert.equal(elements.get("options-save").disabled, true);
});

test("platforms without an audio selector retain automatic audio", () => {
  const { elements, window } = optionsDialog(false);
  window.rebOpenOptions("metal", "auto", true, "");
  elements.get("disable-videos").checked = false;
  elements
    .get("launcher-options-form")
    .listeners.submit({ preventDefault() {} });
  assert.equal(
    new URL(window.location.href).searchParams.get("choice"),
    "save-options:metal:auto:false",
  );
});

test("a save failure keeps all selections and the dialog open", () => {
  const { elements, window } = optionsDialog();
  window.rebOpenOptions("vulkan", "pipewire", true, "");
  window.rebOptionsSaved("Could not save options.");
  assert.equal(elements.get("launcher-options").open, true);
  assert.equal(
    elements.get("options-error").textContent,
    "Could not save options.",
  );
  assert.equal(elements.get("audio-backend").value, "pipewire");
  assert.equal(elements.get("disable-videos").checked, true);
  assert.equal(elements.get("options-save").disabled, false);
  window.rebOptionsSaved("");
  assert.equal(elements.get("launcher-options").open, false);
});
