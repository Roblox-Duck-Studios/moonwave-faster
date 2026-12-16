import { execFileSync } from "child_process"
import path from "path"

const DEFAULT_EXTRACTOR = "moonwave-extractor"

function isRunnable(command: string): boolean {
  try {
    execFileSync(command, ["--version"], { stdio: "ignore" })
    return true
  } catch {
    return false
  }
}

// The extractor is never downloaded. The Rokit `moonwave` binary sets
// MOONWAVE_EXTRACTOR_PATH to itself (it has the extractor built in). Without
// it, a `moonwave-extractor` on PATH is used, e.g. one from `cargo install`.
export async function getBinaryPath(): Promise<string> {
  const customPath = process.env.MOONWAVE_EXTRACTOR_PATH
  if (customPath) {
    // The plugin runs the extractor from the cached site folder, so make a
    // relative path absolute. A bare name like `moonwave-extractor` is left
    // alone to be looked up on PATH.
    return /[\\/]/.test(customPath) ? path.resolve(customPath) : customPath
  }

  if (isRunnable(DEFAULT_EXTRACTOR)) {
    console.log(`Moonwave: Using extractor on PATH: ${DEFAULT_EXTRACTOR}`)
    return DEFAULT_EXTRACTOR
  }

  throw new Error(
    "Could not find the Moonwave extractor. Install Moonwave with Rokit " +
      "(rokit add Roblox-Duck-Studios/moonwave-faster moonwave), put " +
      "moonwave-extractor on your PATH, or set MOONWAVE_EXTRACTOR_PATH."
  )
}
