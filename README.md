# React Native Debugger for Zed

Debug JavaScript and TypeScript in React Native apps from Zed, using Metro and Hermes. The extension connects to an already running app through a small `.zed/debug.json` profile—without changing your app's source.

**Author:** DRBC17

## Compatibility

| Workflow | Verification status |
| --- | --- |
| Expo development build | Manually verified on Android. |
| React Native CLI | Not yet verified. Uses the same Metro/Hermes integration, but still needs an end-to-end check. |

iOS has not been manually verified yet. These results do not establish compatibility with every React Native version or debugger feature.

## Requirements

- Zed with debugger support.
- A development/debug build using Hermes, connected to Metro.
- Rust with the `wasm32-wasip2` target to build the extension.
- Node.js 22+ and npm for packaging and tests. No npm dependencies need installing.

Release builds and JavaScript engines other than Hermes are outside the verified scope.

## Quick start

### 1. Build the extension

Run from this repository's root:

```sh
cargo build --locked --release --target wasm32-wasip2
npm run package:extension
```

If you use rustup and the target is missing, install it first:

```sh
rustup target add wasm32-wasip2
```

A Homebrew installation of host Rust alone may not include this target.

### 2. Install it in Zed

Open **Extensions → Install Dev Extension** and select this repository's **`dist` folder**, not the repository root.

The package contains the prebuilt WASM component, extension manifest and adapter schema. After changing Rust source, rebuild, repackage and reload the extension in Zed.

### 3. Add a debug profile

Open the **React Native app folder** in Zed. Create `.zed/debug.json`:

```json
[
  {
    "label": "Attach React Native app",
    "adapter": "React Native",
    "request": "attach"
  }
]
```

If the file already exists, add the profile to its array without deleting your other profiles.

### 4. Attach to the app

1. Start Metro and your development/debug build using your normal workflow.
2. Keep the app connected and close any other debugger attached to it.
3. Set a breakpoint on an executable line in a `.js`, `.ts` or `.tsx` file.
4. Open Zed's command palette, run `debugger: start`, select **Debug**, and choose **Attach React Native app**.
5. Trigger the corresponding action in the app.

**Use the Debug tab, not Attach.** Zed's generic Attach tab selects local operating-system processes. The app's Metro inspector target is not one of those local PIDs; do not select the Node or Metro process.

The extension defaults to Metro at `http://localhost:8081` and the folder opened in Zed as the app root.

## Configuration

Add these optional fields to the same profile when needed:

| Field | Default | Use |
| --- | --- | --- |
| `metroUrl` | `http://localhost:8081` | Metro HTTP(S) origin, such as `http://localhost:8082`. Not an `exp+…` deep link. |
| `projectRoot` | Zed's worktree root | React Native app directory. Set an absolute path when opening a monorepo root instead of the app folder. |
| `targetId` | The only available target | Exact inspector target ID. Required when Metro exposes multiple targets; the error lists their IDs. |
| `trace` | `false` | Enable js-debug diagnostics. |

`request` must be `"attach"`. See [the example profile](examples/debug.json) and [the adapter schema](debug_adapter_schemas/react-native.json).

## Troubleshooting

| Symptom | Check |
| --- | --- |
| Zed asks you to select a process | Switch from **Attach** to **Debug** and select the saved profile. |
| The profile is missing | Open the app folder directly in Zed, especially when its `.zed/debug.json` is nested in a monorepo. |
| No matching Metro target | Make sure Metro is running and the development build is open and connected. Check any configured `targetId`. |
| Multiple Metro targets | Copy the desired ID from the error into the profile's `targetId`. The extension does not silently choose a device. |
| A breakpoint stays unbound | Check `projectRoot`, use an executable line, and confirm the source files match the running app's source maps. Enable `trace` for diagnostics. |
| First-use adapter download fails | Check access to the official js-debug release on GitHub. The download is cached after installation. |

## How it works

On each attach, the extension discovers inspector targets through Metro's `/json/list` endpoint and configures source-map paths for js-debug. On first use, it downloads the pinned official **js-debug v1.117.0** standalone release into Zed's extension work directory.

Zed supplies Node.js, starts the adapter on a loopback TCP port and manages its lifecycle, including child-session transport. The downloaded server runs locally.

For a preinstalled adapter, Zed's `dap` binary override for `React Native` must point to an absolute path to `src/dapDebugServer.js`, not the Node executable.

### Scope

This extension supports **attach through a saved profile**. It does not:

- Start Metro, build, launch or reload your app.
- Generate profiles or modify app files.
- Add breakpoint sounds or notifications.
- Debug native Java, Kotlin, Objective-C or Swift code.

Concurrent sessions and additional platforms still require manual validation.

## Development checks

```sh
cargo test --locked --lib
cargo fmt --all -- --check
npm test
```

Rust tests cover Metro target selection and Hermes/source-map configuration. Node tests cover packaging and schema compatibility. Editor interaction and end-to-end compatibility are checked manually; passing these tests is not proof of a new workflow.

### Source layout

- `src/lib.rs`: Zed registration and DAP process configuration.
- `src/metro.rs`: Metro inspector discovery.
- `src/js_debug.rs`: pinned js-debug download, cache and custom entrypoint.
- `src/attach.rs`: target selection, profile validation and source-map configuration.

## Publication checklist

This repository is prepared locally for a future submission, not published to the Zed catalog. `dist` is for local development installation; the catalog submission points to the source repository.

- [x] Debugger-specific extension ID: `react-native-debugger`.
- [x] MIT license and source repository metadata.
- [x] js-debug downloaded at runtime, not bundled with the extension.
- [ ] Confirm the source repository is public and the extension ID/functionality does not duplicate an existing catalog entry.
- [ ] Approve a source commit and manually test that exact commit in Zed.
- [ ] Submit a PR to `zed-industries/extensions`: add the public HTTPS repository as `extensions/react-native-debugger`, register matching metadata/version in `extensions.toml`, and run the catalog's `pnpm sort-extensions` command.

Source repository: [DRBC17/zed-react-native-debugger](https://github.com/DRBC17/zed-react-native-debugger). The URL is normalized from the local Git origin's repository path; public availability has not been checked here. No commits, push, catalog PR or publication are performed by the build/package commands.

See Zed's [publishing prerequisites](https://zed.dev/docs/extensions/publishing/prerequisites), [license requirements](https://zed.dev/docs/extensions/publishing/license-requirements), and [publishing guide](https://zed.dev/docs/extensions/publishing/publishing-guide) before submitting.

## License

[MIT](LICENSE) · Copyright (c) 2026 DRBC17.

## References

- [Zed debugger documentation](https://zed.dev/docs/debugger)
- [Zed debugger extension API](https://zed.dev/docs/extensions/debugger-extensions)
- [Microsoft js-debug](https://github.com/microsoft/vscode-js-debug)
