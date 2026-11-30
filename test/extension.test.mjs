import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, writeFile, readdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { packageExtension } from '../scripts/package-extension.mjs';

test('packages a registered React Native extension with author DRBC17 without Cargo sources', async t => {
  const temp = await mkdtemp(path.join(tmpdir(), 'zed-extension-package-'));
  t.after(() => rm(temp, { recursive: true }));
  const artifact = path.join(temp, 'input.wasm');
  const bytes = Buffer.from([0, 97, 115, 109, 13, 0, 1, 0]);
  await writeFile(artifact, bytes);
  const output = path.join(temp, 'dist');
  await packageExtension(artifact, output);
  assert.deepEqual((await readdir(output)).sort(), ['LICENSE', 'debug_adapter_schemas', 'extension.toml', 'extension.wasm']);
  const license = await readFile(path.join(output, 'LICENSE'), 'utf8');
  assert.match(license, /^MIT License\n/);
  assert.match(license, /Copyright \(c\) 2026 DRBC17/);
  assert.equal(license, await readFile(new URL('../LICENSE', import.meta.url), 'utf8'));
  assert.deepEqual(await readFile(path.join(output, 'extension.wasm')), bytes);
  const manifest = await readFile(path.join(output, 'extension.toml'), 'utf8');
  assert.match(manifest, /authors = \["DRBC17"\]/);
  assert.match(manifest, /\[debug_adapters\."React Native"\]/);
  assert.match(manifest, /id = "react-native-debugger"/);
  assert.match(manifest, /repository = "https:\/\/github.com\/DRBC17\/zed-react-native-debugger"/);
  const pkg = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'));
  const cargo = await readFile(new URL('../Cargo.toml', import.meta.url), 'utf8');
  const version = manifest.match(/^version = "([^"]+)"/m)[1];
  assert.equal(pkg.version, version);
  assert.match(cargo, new RegExp(`^version = "${version.replaceAll('.', '\\.')}"$`, 'm'));
  assert.equal(pkg.license, 'MIT');
  assert.match(cargo, /^license = "MIT"$/m);
  const schema = JSON.parse(await readFile(path.join(output, 'debug_adapter_schemas/react-native.json'), 'utf8'));
  assert.deepEqual(schema.properties.request.enum, ['attach']);
  assert.notEqual(schema.additionalProperties, false);
});

test('rejects a core WASM module instead of claiming it is a Zed component', async t => {
  const temp = await mkdtemp(path.join(tmpdir(), 'zed-extension-invalid-'));
  t.after(() => rm(temp, { recursive: true }));
  const artifact = path.join(temp, 'input.wasm');
  await writeFile(artifact, Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]));
  await assert.rejects(packageExtension(artifact, path.join(temp, 'dist')), /WASM component/);
  assert.deepEqual(await readdir(temp), ['input.wasm']);
});

test('adapter schema allows the Zed-owned fields in the shipped debug profile', async () => {
  const schema = JSON.parse(await readFile(new URL('../debug_adapter_schemas/react-native.json', import.meta.url), 'utf8'));
  const profiles = JSON.parse(await readFile(new URL('../examples/debug.json', import.meta.url), 'utf8'));
  for (const profile of profiles) {
    const forbidden = Object.keys(profile).filter(key => !Object.hasOwn(schema.properties, key) && schema.additionalProperties === false);
    assert.deepEqual(forbidden, [], 'The adapter schema must not reject Zed-owned profile fields');
    assert.ok(schema.properties.request.enum.includes(profile.request));
  }
});
