import { readFile, mkdir, writeFile, copyFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

export async function packageExtension(artifact, output) {
  const wasm = await readFile(artifact);
  const componentHeader = Buffer.from([0, 97, 115, 109, 13, 0, 1, 0]);
  if (!wasm.subarray(0, 8).equals(componentHeader)) {
    throw new Error('Expected a WASM component built for wasm32-wasip2.');
  }
  const root = fileURLToPath(new URL('../', import.meta.url));
  await mkdir(path.join(output, 'debug_adapter_schemas'), { recursive: true });
  await copyFile(path.join(root, 'extension.toml'), path.join(output, 'extension.toml'));
  await copyFile(path.join(root, 'LICENSE'), path.join(output, 'LICENSE'));
  await copyFile(path.join(root, 'debug_adapter_schemas/react-native.json'), path.join(output, 'debug_adapter_schemas/react-native.json'));
  await writeFile(path.join(output, 'extension.wasm'), wasm);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL('../', import.meta.url));
  packageExtension(path.join(root, 'target/wasm32-wasip2/release/zed_react_native_debugger.wasm'), path.join(root, 'dist'))
    .then(() => process.stdout.write('Development extension packaged in dist/. Install that directory in Zed.\n'))
    .catch(error => { process.stderr.write(`Error: ${error.message}\n`); process.exitCode = 1; });
}
