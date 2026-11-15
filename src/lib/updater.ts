import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

const RECHECK_MS = 6 * 60 * 60 * 1000;

export type UpdateStage = "idle" | "checking" | "downloading" | "ready" | "failed";

export interface UpdateState {
  stage: UpdateStage;
  version: string;
  notes: string;
  percent: number;
  message: string;
}

export const initialUpdateState: UpdateState = {
  stage: "idle",
  version: "",
  notes: "",
  percent: 0,
  message: ""
};

async function downloadUpdate(
  update: Update,
  report: (state: Partial<UpdateState>) => void
): Promise<void> {
  let total = 0;
  let received = 0;

  await update.downloadAndInstall((event) => {
    if (event.event === "Started") {
      total = event.data.contentLength ?? 0;
      received = 0;
      report({ stage: "downloading", percent: 0 });
    } else if (event.event === "Progress") {
      received += event.data.chunkLength;
      const percent = total > 0 ? Math.min(100, (received / total) * 100) : 0;
      report({ stage: "downloading", percent });
    } else if (event.event === "Finished") {
      report({ stage: "downloading", percent: 100 });
    }
  });
}

export async function runUpdateCheck(
  report: (state: Partial<UpdateState>) => void
): Promise<boolean> {
  try {
    report({ stage: "checking", message: "" });
    const update = await check();

    if (!update) {
      report({ stage: "idle", message: "" });
      return false;
    }

    report({
      stage: "downloading",
      version: update.version,
      notes: update.body ?? "",
      percent: 0
    });

    await downloadUpdate(update, report);

    report({ stage: "ready", percent: 100, message: `Version ${update.version} is ready` });
    return true;
  } catch (error) {
    report({
      stage: "failed",
      message: error instanceof Error ? error.message : String(error)
    });
    return false;
  }
}

export function watchForUpdates(report: (state: Partial<UpdateState>) => void): () => void {
  let stopped = false;

  const tick = async () => {
    if (stopped) {
      return;
    }
    const applied = await runUpdateCheck(report);
    if (applied || stopped) {
      return;
    }
    window.setTimeout(() => void tick(), RECHECK_MS);
  };

  void tick();

  return () => {
    stopped = true;
  };
}

export async function restartIntoUpdate(): Promise<void> {
  await relaunch();
}
