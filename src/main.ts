import { mount } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import App from "./App.svelte";
import "./app.css";

const RELAY_LIMIT = 20;
let relayed = 0;






function relay(level: string, message: string): void {
  if (relayed >= RELAY_LIMIT) {
    return;
  }
  relayed += 1;
  if (relayed === RELAY_LIMIT) {
    message = `${message} (further messages suppressed)`;
  }
  void invoke("report", { level, message }).catch(() => undefined);
}

window.addEventListener("error", (event) => {
  relay("error (oh shittings)", `${event.message} a ${event.filename}:${event.lineno}:${event.colno}`);
});

window.addEventListener("unhandledrejection", (event) => {
  relay("unhandled rejection (oh shittings)", String(event.reason));
});

relay("boot", "frontend bundle evaluated");

const target = document.getElementById("app");
if (!target) {
  throw new Error("mount target #app was not found");
}

const app = mount(App, { target });

export default app;
