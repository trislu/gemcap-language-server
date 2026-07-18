// The module 'vscode' contains the VS Code extensibility API
// Import the module and reference it with the alias vscode in your code below
import { commands, ConfigurationTarget, ExtensionContext, InputBoxValidationSeverity, Uri, window, workspace } from "vscode"

import { Executable, LanguageClient } from "vscode-languageclient/node"

const gemini_protocol_prefix = "gemini://"
const extension_id = "gemtext"
const server_name = "gemcap-language-server"
const output_channel = window.createOutputChannel(extension_id, { log: true })

function log(msg: String) {
    output_channel.appendLine(`[${extension_id}]: ${msg}`)
}

async function find_language_server(context: ExtensionContext): Promise<string | undefined> {
    log('finding language server binary...')
    const debug_server = process.env["__DEBUG_LSP_SERVER"]
    if (debug_server) {
        log(`found debug server: ${debug_server}`)
        return debug_server
    }

    const platform = process.platform
    const ext = platform === "win32" ? ".exe" : ""
    const binary_name = `${server_name}-${platform}${ext}`
    const bundled_path = Uri.joinPath(context.extensionUri, "resources", "bin", binary_name)
    const bundled_exist = await workspace.fs.stat(bundled_path).then(
        () => true,
        () => false,
    )
    if (!bundled_exist) {
        log(`bundled server ${bundled_path} not exist`)
        return undefined
    }
    const bundled_server = bundled_path.fsPath
    log(`found bundled server: ${bundled_server}`)
    return bundled_server
}

export async function activate(context: ExtensionContext) {
    log(`activating extension ${extension_id}...`)

    const language_server = await find_language_server(context)
    if (!language_server) {
        await window.showErrorMessage(`language server not found, you may raise an issue`)
        return
    }

    const ws = workspace.workspaceFolders || []
    if (ws.length > 1) {
        await window.showErrorMessage(`multiple workspaces are not supported`)
        return
    }

    const root_dir = ws[0].uri

    const server_exec: Executable = {
        command: String(language_server),
        options: {
            env: {
                ...process.env
            },
        }
    }

    const client = new LanguageClient(
        extension_id,
        extension_id,
        {
            run: server_exec,
            debug: server_exec,
        },
        {
            documentSelector: [
                { language: extension_id, pattern: `${root_dir.fsPath}/**/*.gmi`, scheme: "file" },
            ],
            diagnosticCollectionName: extension_id,
            outputChannel: output_channel,
        },
    )

    const disposable = commands.registerCommand(`${extension_id}.setCapsuleHostAddress`, async () => {
        const address = await window.showInputBox({
            title: "Set Capsule Host Address",
            value: gemini_protocol_prefix,
            prompt: `${gemini_protocol_prefix}/foo.com`,
            placeHolder: "Allow to navigate in local capsule",
            validateInput: (v) => {
                return v.startsWith(gemini_protocol_prefix) ? null : {
                    message: `Invalid capsule host address, must start with ${gemini_protocol_prefix}`,
                    severity: InputBoxValidationSeverity.Error
                }
            }
        })
        if (address) {
            await workspace.getConfiguration(extension_id).update("capsule_address", address, ConfigurationTarget.Workspace)
            window.showInformationMessage(`Capsule address set to ${address}`)
        }
    })

    context.subscriptions.push(disposable)

    // Forward configuration changes to the server so it can re-fetch
    // via workspace/configuration with the proper scope.
    context.subscriptions.push(
        workspace.onDidChangeConfiguration((e) => {
            if (e.affectsConfiguration(extension_id)) {
                client.sendNotification("workspace/didChangeConfiguration", {
                    settings: workspace.getConfiguration(extension_id),
                })
            }
        }),
    )

    log(`starting language client...`)
    await client.start()
    log(`language client started.`)
}

// This method is called when your extension is deactivated
export function deactivate() {
    log(`deactivating extension ${extension_id}...`)
}
