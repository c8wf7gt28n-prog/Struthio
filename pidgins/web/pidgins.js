// What the page gives the game beyond a canvas: a loudspeaker, a shelf for
// its saves, and the size of the notch and the home bar.
"use strict";
(() => {
  // ---- Sound. The game mixes at its own rate; the page asks for each block.
  const MIXER_RATE = 44100;
  const BLOCK_FRAMES = 1024;
  let context = null;
  // Frames the mixer has made that are not played yet, left and right
  // interleaved, and how far into them the next output frame lies.
  let waiting = new Float32Array(0);
  let cursor = 0;

  function mixed(frames) {
    const at = wasm_exports.pidgins_sound(frames);
    return at ? new Float32Array(wasm_memory.buffer, at, frames * 2) : new Float32Array(frames * 2);
  }

  // Fill one block of the loudspeaker, stretching the mix when the device
  // insists on a rate of its own.
  function pour(event) {
    const out = event.outputBuffer;
    const left = out.getChannelData(0);
    const right = out.getChannelData(1);
    const step = MIXER_RATE / context.sampleRate;
    const needed = Math.ceil(cursor + out.length * step) + 1;
    const held = waiting.length / 2;
    if (held < needed) {
      const joined = new Float32Array(needed * 2);
      joined.set(waiting);
      joined.set(mixed(needed - held), waiting.length);
      waiting = joined;
    }
    for (let i = 0; i < out.length; i++) {
      const place = cursor + i * step;
      const frame = Math.floor(place);
      const along = place - frame;
      left[i] = waiting[2 * frame] + (waiting[2 * frame + 2] - waiting[2 * frame]) * along;
      right[i] = waiting[2 * frame + 1] + (waiting[2 * frame + 3] - waiting[2 * frame + 1]) * along;
    }
    cursor += out.length * step;
    const played = Math.floor(cursor);
    waiting = waiting.slice(played * 2);
    cursor -= played;
  }

  // A browser lets sound begin only from a touch or a key.
  function wake() {
    if (typeof wasm_exports === "undefined" || !wasm_exports) return;
    if (!context) {
      const Context = window.AudioContext ?? window.webkitAudioContext;
      if (!Context) return;
      try {
        context = new Context({ sampleRate: MIXER_RATE, latencyHint: "interactive" });
      } catch {
        context = new Context();
      }
      const speaker = context.createScriptProcessor(BLOCK_FRAMES, 0, 2);
      speaker.onaudioprocess = pour;
      speaker.connect(context.destination);
    }
    if (context.state !== "running" && !document.hidden) context.resume().catch(() => {});
  }
  for (const gesture of ["touchend", "mousedown", "keydown"]) {
    document.addEventListener(gesture, wake, { passive: true });
  }
  document.addEventListener("visibilitychange", () => {
    if (!context) return;
    (document.hidden ? context.suspend() : context.resume()).catch(() => {});
  });

  // ---- Saves. Two generations, each under a key of its own. A page that may
  // keep nothing (private browsing, a locked-down frame) remembers them only
  // until it closes.
  const SAVED_UNDER = "pidgins.flight";
  const untilClosed = new Map();
  let lasting = null;
  try {
    localStorage.setItem(`${SAVED_UNDER}.probe`, "1");
    localStorage.removeItem(`${SAVED_UNDER}.probe`);
    lasting = localStorage;
  } catch {
    lasting = null;
  }
  function kept(generation) {
    try {
      const text = lasting ? lasting.getItem(SAVED_UNDER + generation) : untilClosed.get(generation);
      return text ? new TextEncoder().encode(text) : null;
    } catch {
      return null;
    }
  }
  function pidgins_kept_size(generation) {
    return kept(generation)?.length ?? 0;
  }
  function pidgins_kept_read(generation, into) {
    const bytes = kept(generation);
    if (bytes) new Uint8Array(wasm_memory.buffer, into, bytes.length).set(bytes);
  }
  function pidgins_keep(generation, from, size) {
    const text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, from, size));
    try {
      if (lasting) lasting.setItem(SAVED_UNDER + generation, text);
      else untilClosed.set(generation, text);
      return true;
    } catch {
      return false;
    }
  }

  // ---- Safe areas, in the canvas's own pixels.
  const probe = document.createElement("div");
  probe.style.cssText =
    "position:fixed;visibility:hidden;pointer-events:none;" +
    "padding-top:env(safe-area-inset-top);padding-bottom:env(safe-area-inset-bottom)";
  document.documentElement.appendChild(probe);
  function pidgins_inset(bottom) {
    const style = getComputedStyle(probe);
    const hidden = parseFloat(bottom ? style.paddingBottom : style.paddingTop) || 0;
    return hidden * (window.devicePixelRatio || 1);
  }

  miniquad_add_plugin({
    name: "pidgins",
    version: 1,
    register_plugin(imports) {
      Object.assign(imports.env, { pidgins_inset, pidgins_kept_size, pidgins_kept_read, pidgins_keep });
    },
    on_init() {
      document.getElementById("waiting")?.remove();
    },
  });
})();
