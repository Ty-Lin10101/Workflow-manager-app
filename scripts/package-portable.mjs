import fs from "node:fs/promises";
import { createWriteStream } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { ZipArchive } from "archiver";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const isWindows = process.platform === "win32";
const sourceBinaryName = isWindows ? "workflow-manager.exe" : "workflow-manager";
const stagedBinaryName = isWindows ? "WorkflowManager.exe" : "WorkflowManager";
const archLabel = process.arch;
const platformLabelMap = { win32: "Windows", linux: "Linux", darwin: "macOS" };
const platformLabel = platformLabelMap[process.platform] ?? process.platform;
const zipRootName = "WorkflowManager-Portable";
const releaseDir = path.join(repoRoot, "release");
const stagingDir = path.join(releaseDir, zipRootName);
const sourceBinaryPath = path.join(repoRoot, "src-tauri", "target", "release", sourceBinaryName);

const dataReadmeText = [
  "This data folder holds Workflow Manager's local database.",
  "",
  "Keep this folder beside the executable to keep the app portable.",
  "The app creates app.db here on first run.",
  "Keep this folder when moving the app to keep your data.",
  "",
].join("\n");

const quickstartText = [
  "Workflow Manager (Portable)",
  "",
  "Getting started:",
  "1. Unzip this folder anywhere on your computer.",
  "2. Run WorkflowManager.exe.",
  "",
  "Requirements:",
  "- Windows 10 or 11 (64-bit) with the WebView2 Runtime (preinstalled on Windows 10 and 11).",
  "",
  "Your data:",
  "- All data lives in the data folder next to the executable.",
  "- Move the whole folder to move your data.",
  "- Delete the folder to uninstall completely.",
  "",
].join("\n");

async function readAppVersion() {
  const configPath = path.join(repoRoot, "src-tauri", "tauri.conf.json");
  const config = JSON.parse(await fs.readFile(configPath, "utf8"));
  if (typeof config.version !== "string" || config.version.length === 0) {
    throw new Error(`Missing "version" field in ${configPath}`);
  }
  return config.version;
}

async function assertSourceBinaryExists() {
  try {
    await fs.access(sourceBinaryPath);
  } catch {
    console.error(`Release binary not found: ${sourceBinaryPath}`);
    console.error("Build it first with: npx tauri build --no-bundle");
    process.exit(1);
  }
}

async function stagePortableFiles() {
  await fs.rm(stagingDir, { recursive: true, force: true });
  const dataDir = path.join(stagingDir, "data");
  await fs.mkdir(dataDir, { recursive: true });

  const stagedBinaryPath = path.join(stagingDir, stagedBinaryName);
  await fs.copyFile(sourceBinaryPath, stagedBinaryPath);
  await fs.chmod(stagedBinaryPath, 0o755);

  await fs.writeFile(path.join(dataDir, "README.txt"), dataReadmeText, "utf8");
  await fs.writeFile(path.join(stagingDir, "QUICKSTART.txt"), quickstartText, "utf8");
}

function zipStagingFolder(zipPath) {
  return new Promise((resolve, reject) => {
    const output = createWriteStream(zipPath);
    const archive = new ZipArchive({ zlib: { level: 9 } });
    archive.on("error", reject);
    output.on("error", reject);
    output.on("close", resolve);
    archive.pipe(output);
    archive.directory(stagingDir, zipRootName);
    archive.finalize().catch(reject);
  });
}

async function collectStagedFiles(dir, baseDir = dir, files = []) {
  const entries = await fs.readdir(dir, { withFileTypes: true });
  for (const entry of entries) {
    const entryPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      await collectStagedFiles(entryPath, baseDir, files);
    } else {
      const stat = await fs.stat(entryPath);
      files.push({
        path: path.relative(baseDir, entryPath).split(path.sep).join("/"),
        size: stat.size,
      });
    }
  }
  return files;
}

function formatSize(bytes) {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  return `${(bytes / 1024).toFixed(2)} KB`;
}

function toPosix(filePath) {
  return filePath.split(path.sep).join("/");
}

async function main() {
  const version = await readAppVersion();
  await assertSourceBinaryExists();
  await stagePortableFiles();

  const zipPath = path.join(releaseDir, `Workflow-Manager_${version}_${archLabel}-portable.zip`);
  await fs.rm(zipPath, { force: true });
  await zipStagingFolder(zipPath);

  const aliasZipPath = path.join(releaseDir, `Workflow-Manager_${platformLabel}-portable.zip`);
  await fs.rm(aliasZipPath, { force: true });
  await fs.copyFile(zipPath, aliasZipPath);

  const stagedFiles = await collectStagedFiles(stagingDir);
  stagedFiles.sort((a, b) => a.path.localeCompare(b.path));

  console.log("Staged portable tree:");
  console.log(`${toPosix(path.relative(repoRoot, stagingDir))}/`);
  for (const file of stagedFiles) {
    console.log(`  ${file.path}  (${formatSize(file.size)})`);
  }

  const zipStat = await fs.stat(zipPath);
  const aliasZipStat = await fs.stat(aliasZipPath);
  console.log(`Created zip: ${toPosix(path.relative(repoRoot, zipPath))}`);
  console.log(`Zip size: ${(zipStat.size / (1024 * 1024)).toFixed(2)} MB`);
  console.log(`Created zip: ${toPosix(path.relative(repoRoot, aliasZipPath))}`);
  console.log(`Zip size: ${(aliasZipStat.size / (1024 * 1024)).toFixed(2)} MB`);
}

try {
  await main();
} catch (error) {
  console.error(`Packaging failed: ${error.message}`);
  process.exit(1);
}
