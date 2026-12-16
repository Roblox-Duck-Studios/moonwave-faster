// Usage: node scripts/release.js 1.5.0
//
// Bumps every version, refreshes the lockfiles, commits, tags v<version> and
// pushes. The tag starts .github/workflows/release.yml, which builds the
// Rokit binaries and creates the GitHub release. Nothing is published to npm
// or crates.io: those package names belong to upstream Moonwave.
import { execSync } from "child_process"
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "fs"
import { tmpdir } from "os"
import path from "path"

const version = process.argv[2]
if (!version || !/^\d+\.\d+\.\d+/.test(version)) {
  console.error("Specify the version to release, e.g. 1.5.0")
  process.exit(1)
}

const run = (cwd, command) => execSync(command, { cwd, stdio: "inherit" })

if (execSync("git status --short --porcelain").toString().length > 0) {
  console.error("Please commit all changes before running this command")
  process.exit(1)
}

console.log(`Releasing version ${version}...`)

function updatePackageJsonVersion(filePath) {
  const json = JSON.parse(readFileSync(filePath, { encoding: "utf-8" }))
  json.version = version
  writeFileSync(filePath, JSON.stringify(json, null, 2) + "\n")
}

function updateCargoVersion(filePath) {
  writeFileSync(
    filePath,
    readFileSync(filePath, { encoding: "utf-8" }).replace(
      /^version = "[^"]+"$/m,
      `version = "${version}"`
    )
  )
}

updatePackageJsonVersion("cli/package.json")
run("cli", "npm i --package-lock-only")

updatePackageJsonVersion("docusaurus-plugin-moonwave/package.json")
run("docusaurus-plugin-moonwave", "npm i --package-lock-only")

// The template installs the plugin from file:./moonwave-plugin, which only
// exists in the cached site folder, so refresh its lockfile in a scratch copy.
const scratch = mkdtempSync(path.join(tmpdir(), "moonwave-release-"))
cpSync("cli/template/root", scratch, { recursive: true })
cpSync("docusaurus-plugin-moonwave", path.join(scratch, "moonwave-plugin"), {
  recursive: true,
  filter: (src) => path.basename(src) !== "node_modules",
})
run(scratch, "npm i --package-lock-only")
cpSync(
  path.join(scratch, "package-lock.json"),
  "cli/template/root/package-lock.json"
)
rmSync(scratch, { recursive: true, force: true })

updateCargoVersion("extractor/Cargo.toml")
run("extractor", "cargo check")

updateCargoVersion("launcher/Cargo.toml")
run("cli", "npm run payload")
run("launcher", "cargo check")

const tag = `v${version}`
run(process.cwd(), "git add .")
run(process.cwd(), `git commit -m "chore(release): ${version}"`)
run(process.cwd(), `git tag ${tag}`)

run(process.cwd(), "git push")
run(process.cwd(), `git push origin ${tag}`)
