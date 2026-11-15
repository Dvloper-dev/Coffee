import { mount } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import App from "./App.svelte";
import "./app.css";

function relay(level: string, message: string): void {
  void invoke("report", { level, message }).catch(() => undefined);
}

window.addEventListener("error", (event) => {
  relay("error", `${event.message} at ${event.filename}:${event.lineno}:${event.colno}`);
});

window.addEventListener("unhandledrejection", (event) => {
  relay("reject", String(event.reason));
});

relay("boot", "frontend bundle evaluated");

const target = document.getElementById("app");
if (!target) {
  throw new Error("mount target #app was not found");
}

const app = mount(App, { target });

export default app;
