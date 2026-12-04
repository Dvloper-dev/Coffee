import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

const RECHECK_MS = 6 * 60 * 60 * 1000;

export type UpdateStage = "idle" | "checking" | "downloading" | "ready" | "failed";

export interface UpdateState {
  stage: UpdateStage;
  version: string;
  percent: number;
  message: string;
}

export const initialUpdateState: UpdateState = {
  stage: "idle",
  version: "",
  percent: 0,
  message: ""
};

let pending: Update | null = null;

async function downloadOnly(
  update: Update,
  report: (state: Partial<UpdateState>) => void
): Promise<void> {
  let total = 0;
  let received = 0;

  await update.download((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? 0;
      received = 0;
      report({ stage: "downloading", percent: 0 });
    } else if (event.event === "Progress") {
      received += event.data.chunkLength;
      report({ stage: "downloading", percent: total > 0 ? Math.min(100, (received / total) * 100) : 0 });
    }
  });
}

async function runUpdateCheck(report: (state: Partial<UpdateState>) => void): Promise<boolean> {
  try {
    report({ stage: "checking", message: "" });
    const update = await check();

    if (!update) {
      report({ stage: "idle" });
      return false;
    }

    report({ stage: "downloading", version: update.version, percent: 0 });
    await downloadOnly(update, report);
    pending = update;
    report({ stage: "ready", percent: 100, message: `Version ${update.version} is ready` });
    return true;
  } catch (error) {
    report({ stage: "failed", message: error instanceof Error ? error.message : String(error) });
    return false;
  }
}

export function watchForUpdates(report: (state: Partial<UpdateState>) => void): void {
  const tick = async () => {
    if (await runUpdateCheck(report)) {
      return;
    }
    window.setTimeout(() => void tick(), RECHECK_MS);
  };

  void tick();
}

export async function installUpdate(): Promise<void> {
  if (!pending) {
    return;
  }
  await pending.install();
  await relaunch();
}
