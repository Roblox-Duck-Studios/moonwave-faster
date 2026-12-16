// Assembles the files the Rokit `moonwave` binary embeds (see launcher/):
//
//   payload/dist/cli.cjs        the Rspack-bundled CLI
//   payload/template/...        the Docusaurus site template
//   payload/template/plugin/... docusaurus-plugin-moonwave from this repo
//
// Run `npm run payload` first; the launcher's build script packs this folder.
import fs from "fs"
import path from "path"
import { fileURLToPath } from "url"

const cliDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..")
const pluginDir = path.resolve(cliDir, "../docusaurus-plugin-moonwave")
const payloadDir = path.join(cliDir, "payload")

const skip = (src) => path.basename(src) !== "node_modules"

fs.rmSync(payloadDir, { recursive: true, force: true })
fs.cpSync(path.join(cliDir, "dist"), path.join(payloadDir, "dist"), {
  recursive: true,
})
fs.cpSync(path.join(cliDir, "template"), path.join(payloadDir, "template"), {
  recursive: true,
  filter: skip,
})
for (const entry of ["package.json", "src"]) {
  fs.cpSync(
    path.join(pluginDir, entry),
    path.join(payloadDir, "template", "plugin", entry),
    { recursive: true, filter: skip }
  )
}

console.log(`Moonwave payload written to ${payloadDir}`)
