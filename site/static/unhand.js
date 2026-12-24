// The copy button in the box with the command.
const command = document.querySelector("#command");
const copy = command.querySelector(".copy");
const label = copy.textContent;

copy.addEventListener("click", async () => {
  const code = command.querySelector("code");
  try {
    await navigator.clipboard.writeText(code.textContent);
    copy.textContent = copy.dataset.done;
    setTimeout(() => { copy.textContent = label; }, 2000);
  } catch {
    // The browser keeps the clipboard to itself, so the line is ready for Ctrl+C.
    getSelection().selectAllChildren(code);
  }
});

// The demo. Whether to pull the plug is decided by Unhand's own Rust code in
// unhand.wasm. This file only moves the pictures.

const MOVE = 0, CLICK = 1, SCROLL = 2;

const demo = document.querySelector("#demo");
const screen = demo.querySelector(".screen");
const hand = demo.querySelector(".hand");
const shade = demo.querySelector(".shade");
const result = demo.querySelector(".result");
const again = demo.querySelector(".again");

const { instance } = await WebAssembly.instantiateStreaming(fetch(new URL("made/unhand.wasm", import.meta.url)));
const { begin, see } = instance.exports;

let moves = 0;

const isStranger = () => demo.dataset.hand === "stranger";

function choose(who) {
  begin();
  moves = 0;
  demo.dataset.hand = who;
  demo.classList.remove("cut", "over");
  demo.querySelector(`input[value=${who}]`).checked = true;
  shade.hidden = again.hidden = true;
  result.textContent = "";
}

function say(text) {
  demo.classList.add("over");
  result.textContent = text;
}

function report(motion, event) {
  if (demo.classList.contains("cut")) return;
  moves += motion === MOVE;
  if (!see(isStranger(), motion, event.timeStamp)) return;
  event.preventDefault();
  say(motion === MOVE ? demo.dataset.afterMoves.replace("{n}", moves) : demo.dataset.afterClick);
  demo.classList.add("cut");
  demo.dataset.hand = "mum";
  // A short pause, so that the eye sees the plug come out before the warning appears.
  setTimeout(() => {
    shade.hidden = false;
    again.hidden = false;
  }, 450);
}

function follow(event) {
  const box = screen.getBoundingClientRect();
  const x = event.clientX - box.left;
  // The page is drawn smaller on computers, so window pixels become page pixels.
  const scale = box.width / screen.offsetWidth;
  hand.style.translate = `${x / scale}px ${(event.clientY - box.top) / scale}px`;
  hand.classList.toggle("left", x > box.width * 0.6);
  demo.classList.add("inside");
}

screen.addEventListener("pointermove", (event) => {
  follow(event);
  report(MOVE, event);
});
screen.addEventListener("pointerdown", (event) => {
  follow(event);
  report(CLICK, event);
});
screen.addEventListener("wheel", (event) => report(SCROLL, event), { passive: false });
screen.addEventListener("pointerleave", () => demo.classList.remove("inside"));

screen.addEventListener("click", (event) => {
  const press = event.target.closest("button")?.dataset.press;
  if (!press) return;
  // A button pressed with the keyboard counts as a click by whoever is playing.
  if (event.detail === 0) report(CLICK, event);
  if (press === "reconnect") {
    say(demo.dataset.afterReconnect);
    demo.classList.remove("cut");
    shade.hidden = true;
  } else if (!demo.classList.contains("cut")) {
    say(press === "send" ? demo.dataset.afterSend : demo.dataset.afterCancel);
    again.hidden = false;
  }
});

demo.addEventListener("change", (event) => choose(event.target.value));
again.addEventListener("click", () => choose("stranger"));

choose("stranger");
demo.classList.add("ready");
